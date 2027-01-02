# Property catalog: independent payload pools

<!-- line anchors: pinned -->

> Dated note, 2026-10-12, #989 (spec #988 amendment A1): the host wire has one
> unversioned contract, so every clause here that names a protocol version,
> numbered revision, version-skew refusal, or retired-field refusal is
> invalidated. At the #989 head, the frame header is `len`, `type`, `flags`,
> `channel`, `epoch`, `corr` (20 bytes) with no version byte, and every reader
> validates the complete header before allocating or reading the body; a frame of the former 21-byte layout never reaches the ring, because the former proof domains fail authentication first; the grant is 124 bytes and
> carries no layout version, the lifecycle page carries no layout version, and
> the setup grant and activation carry no descriptor schema or wire version.
> Line anchors into files #989 changed are as of their earlier recorded head.

Scope: `crates/shm-transport`, `crates/host-runtime/src/ring_transport.rs` and
its callers, `packages/shm-native`, and the TypeScript host client where a
transport property is only observable there. Domain: the payload-pool transport
that replaced the FIFO ring (specification: GitHub issue #524; implementation
tasks #546, #548, #552, #550).

Provenance: the record set is the 41 canonical slugs the Independent Payload
Pools specification (#524, "Property catalog") enumerates by acceptance section:
37 safety, 3 liveness, 1 reachability. The set now has 40 active records and
one invalidated model-only record, `capacity-model-conservation`.
The original check semantics are 39 `always`,
1 `unreachable` (the forbidden-operation observers), and 1 `reachable`; the
specification's `always-or-unreached` and `sometimes` records are expressed as
`always` checks whose situation markers carry the enabling-state obligation,
because every optional path they described is now unconditional in the
replacement. Of the original 64 situation markers, 63 remain required;
`model.self_checks_run` retired with the capacity model. The three instrumented
forbidden-operation observers are preserved; the two further forbidden
operations are design guarantees without a code point (see below). Records were authored against the tree of this catalog's introducing commit on
branch `payload-pools/546-owned-pool-transport`; every `file:line` was resolved
by search at authoring time and re-resolved against the branch head after later
commits on the branch moved code (every reference was checked to name the same
line text, or a named replacement where the cited code changed). The lines of
`crates/host-runtime/src/ring_transport.rs` and `crates/shm-transport/src/profile.rs`
cited here were re-resolved again for #1573, on 24 December 2026, and name that
tree whatever a record's `Confidence` field says; the evidence files that change did
not edit keep their older lines. Read
[../METHOD.md](../METHOD.md) before changing this directory.

A documented guarantee is a claim under test. `Exercised` names the witness
that constructs the record's enabling state at HEAD; `not yet` and `partial`
records name the implementation task that owns the missing witness. Nothing
here is performance evidence. The capacity research model and its results
were removed; its invalidated record preserves only historical traceability.

## Reachability classes

- `default-production`: reached by the shipped daemon, native addon, or clients
  with no special configuration.
- `test-only`: obligations of the verification apparatus itself (CI selection,
  fixtures, fuzz adapters, the capacity model).

No record is `explicit-config-only`.

## Forbidden-operation observers

Three code points must never execute inside a lease's final drop. They are
implemented as `unreachable` observers in `crates/shm-transport/src/lease.rs`
(`lease::observers`) and asserted by `worker-drop-forbidden-operations`:

| Observer | Forbidden operation |
| --- | --- |
| `ring_call` | any `Ring` entry point |
| `slot_wait` | parking for a descriptor slot |
| `free_list_mutation` | any free-list push or pop |

Two further forbidden operations, allocating a completion node and crossing
the N-API boundary, have no code point in this crate. The pool publishes a
completion into a fixed cell, so no node exists to allocate, and the N-API
boundary lives in the native addon. They are stated as guarantees of the
design, not observed as code points; `environment-finalizer-confinement`
covers the addon side.

## Situation markers

63 constant markers name currently required independent enabling states. Each is listed
in its record's `Required faults and enabling state` line as `marker:<name>`.
A marker fires on a correct implementation; none asserts a violation.

## Index

| Slug | Type | Reachability | Check | Exercised |
| --- | --- | --- | --- | --- |
| `descriptor-private-snapshot` | safety | default-production | `always` | yes |
| `descriptor-capacity-independent-of-payload` | safety | default-production | `always` | yes |
| `payload-identity-authorizes-reuse` | safety | default-production | `always` | yes |
| `released-block-reuse-preserves-held-bytes` | safety | default-production | `always` | yes |
| `class-allocation-conservation` | safety | default-production | `always` | yes |
| `completion-cell-final-owner-once` | safety | default-production | `always` | yes |
| `worker-drop-forbidden-operations` | safety | default-production | `unreachable` | yes |
| `capacity-wake-progress` | liveness | default-production | `always` | yes |
| `wake-failure-preserves-published-ownership` | safety | default-production | `always` | yes |
| `retained-mapping-lifetime` | safety | default-production | `always` | yes |
| `application-frame-interoperability` | safety | default-production | `always` | yes |
| `sole-identifiers-before-activation` | safety | default-production | `always` | yes |
| `validated-setup-geometry` | safety | default-production | `always` | yes |
| `authentication-transcript-boundary` | safety | default-production | `always` | yes |
| `structural-rejection-before-dispatch` | safety | default-production | `always` | yes |
| `shared-copy-source-access` | safety | default-production | `always` | yes |
| `owned-lease-thread-boundary` | safety | default-production | `always` | yes |
| `private-decode-input-stability` | safety | default-production | `always` | yes |
| `request-conversion-completion-ownership` | safety | default-production | `always` | yes |
| `native-alias-closure-before-transfer` | safety | default-production | `always` | yes |
| `partial-close-token-conservation` | safety | default-production | `always` | yes |
| `environment-finalizer-confinement` | safety | default-production | `always` | yes |
| `response-retention-isolation` | safety | default-production | `always` | yes |
| `complete-capacity-admission` | safety | default-production | `always` | yes |
| `terminal-credit-follows-storage` | safety | default-production | `always` | yes |
| `reserved-progress-under-data-exhaustion` | liveness | default-production | `always` | yes |
| `reserved-publication-order` | safety | default-production | `always` | yes |
| `partial-setup-reclaims-only-unexposed-resources` | safety | default-production | `always` | yes |
| `bounded-refusal-and-recovery` | liveness | default-production | `always` | yes |
| `direct-serialization-commit-boundary` | safety | default-production | `always` | yes |
| `terminal-encoding-reserve-bound` | safety | default-production | `always` | yes |
| `send-outcome-no-generic-replay` | safety | default-production | `always` | yes |
| `reclamation-diagnostics-meaning` | safety | default-production | `always` | yes |
| `single-replacement-surface` | safety | test-only | `always` | yes |
| `integration-gate-dependency-selection` | safety | test-only | `always` | yes |
| `unsafe-witness-selection` | safety | test-only | `always` | yes |
| `acceptance-artifact-provenance` | safety | test-only | `always` | yes |
| `real-process-current-layout-witness` | reachability | test-only | `reachable` | yes |
| `malformed-fixture-valid-baseline` | safety | test-only | `always` | yes |
| `fuzz-adapter-current-contract` | safety | test-only | `always` | yes |
| `capacity-model-conservation` | safety | test-only | `always` (retired) | not yet (invalidated) |

## Ownership, framing, and progress

### descriptor-private-snapshot

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `copy_descriptor` (`crates/shm-transport/src/backend/ring.rs`) is the receiver's only read of a slot: four fixed-width atomic loads after the Acquire on `published`, and `try_receive` validates and uses only that copy; `descriptor_copy_races_a_concurrent_slot_rewrite` (Miri CI witness) rewrites the block and body length from another thread while the receiver copies and validates, and Miri finds no data race while every accepted copy fits its block and every other copy is refused; `descriptor_snapshot_is_copied_out_field_by_field_and_validated` shows a later rewrite changes nothing the receiver holds; `crates/shm-transport/src/backend/ring.rs` forged-field test refuses every forged field. The handoff reviews at the closing-evidence head: unsafe-review returned SAFETY: APPROVED (each field copied once, validation and lease construction use only the copy, the CAS is AcqRel); invariant-test-review found the forged-field test proves structural rejection but not the no-reread rule, which is enforced by the single `copy_descriptor` call and by `PoolDescriptor` holding plain owned words, not by a test.
Guarantee: The receiver validates only a private copy of the four descriptor words taken once under the Acquire on `published`; no check rereads shared memory and no lease references the slot.
Check: `always` - after `try_receive_inner` returns, the lease's block, generation, and body length equal the values `PoolDescriptor::from_untrusted` captured, whatever the slot holds now; the semantics are `always` because the property must hold on every receive, not only when a rewrite occurs.
Fault/timing angle: The window between the four relaxed loads and the compare-exchange on `consumed`, during which a peer may rewrite the slot.
Required faults and enabling state: A peer rewrite of a slot field after publication; the consumer must have observed `published` past that slot. Markers: marker:`pool.slot_rewritten_after_publication`, marker:`pool.consumer_saw_published_sequence`.
Confidence: high - [evidence](evidence/descriptor-private-snapshot.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1453`; `crates/shm-transport/src/descriptor.rs:222`; `crates/shm-transport/src/backend/ring.rs:1501`.
Existing check: `copy_descriptor` (`crates/shm-transport/src/backend/ring.rs`) is the receiver's only read of a slot: four fixed-width atomic loads after the Acquire on `published`, and `try_receive` validates and uses only that copy; `descriptor_copy_races_a_concurrent_slot_rewrite` (Miri CI witness) rewrites the block and body length from another thread while the receiver copies and validates, and Miri finds no data race while every accepted copy fits its block and every other copy is refused; `descriptor_snapshot_is_copied_out_field_by_field_and_validated` shows a later rewrite changes nothing the receiver holds; `crates/shm-transport/src/backend/ring.rs` forged-field test refuses every forged field. The handoff reviews at the closing-evidence head: unsafe-review returned SAFETY: APPROVED (each field copied once, validation and lease construction use only the copy, the CAS is AcqRel); invariant-test-review found the forged-field test proves structural rejection but not the no-reread rule, which is enforced by the single `copy_descriptor` call and by `PoolDescriptor` holding plain owned words, not by a test.
Impact: A receiver that rereads the slot could validate one value and lease another, exposing bytes outside the block or a body longer than the block holds.
Open questions: None. A test that rewrites the slot between the copy and lease construction inside `try_receive_inner` would need a hook in the receive path; the rule stands by inspection and by type.

### descriptor-capacity-independent-of-payload

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2328` publishes past a one-slot ordinary depth after the consumer acknowledges while still holding the payload; `crates/shm-transport/tests/ring.rs:486` does the same across processes.
Guarantee: Acknowledging a descriptor makes its queue slot reusable by the producer without the payload having returned and without the request having completed (R1).
Check: `always` - immediately after `try_receive` returns a lease, the producer's `descriptors_outstanding` is one lower than before and a reservation that was `Exhausted` on descriptor headroom alone now succeeds, while `outstanding_returns` still counts the held lease.
Fault/timing angle: None; the property is structural. The interesting window is a producer parked on descriptor exhaustion when the acknowledgement arrives.
Required faults and enabling state: Ordinary descriptor headroom exhausted with every published payload still held by its lease. Markers: marker:`pool.ordinary_descriptors_exhausted`, marker:`pool.payload_held_across_consumption`.
Confidence: high - [evidence](evidence/descriptor-capacity-independent-of-payload.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1270`; `crates/shm-transport/src/backend/ring.rs:1497`; `crates/shm-transport/src/backend/retained.rs:629`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2328` publishes past a one-slot ordinary depth after the consumer acknowledges while still holding the payload; `crates/shm-transport/tests/ring.rs:486` does the same across processes.
Impact: Retained payloads would stop publication regardless of unused blocks, the FIFO coupling the replacement removes.
Open questions:

- Handoff: test-strategy for a seeded schedule that interleaves acknowledgement and return.

### payload-identity-authorizes-reuse

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2753` and `crates/shm-transport/src/backend/ring.rs:2658`; `crates/shm-transport/tests/contract.rs:116` covers the pure validator.
Guarantee: A block is reused only when its completion cell holds exactly the generation the producer issued; a stale cell frees nothing, a cell ahead of any issued generation quarantines, and no pointer or peer offset is ever consulted (KTD2).
Check: `always` - in `reclaim_completions`, every block pushed to a free list satisfies `cell == ledger.generations[block]`, and every observed `cell > generation` ends in quarantine before any free-list mutation.
Fault/timing angle: A stale return landing after the block was reused with a newer generation; a forged cell value above the issued generation.
Required faults and enabling state: A block reused at least once (generation >= 2) with a late return of the earlier generation; a cell written past the issued generation. Markers: marker:`pool.block_reused_with_newer_generation`, marker:`pool.completion_cell_ahead_of_issue`.
Confidence: high - [evidence](evidence/payload-identity-authorizes-reuse.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1171`; `crates/shm-transport/src/backend/retained.rs:602`; `crates/shm-transport/src/descriptor.rs:222`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2753` and `crates/shm-transport/src/backend/ring.rs:2658`; `crates/shm-transport/tests/contract.rs:116` covers the pure validator.
Impact: A stale or forged return could free a block a newer occupant still reads, the early-reuse stop condition.
Open questions:

- Handoff: unsafe-review for the Acquire/Release pairing on the cell.

### released-block-reuse-preserves-held-bytes

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2338` holds A for `2*depth+1` reuses of B; `crates/shm-transport/tests/ring.rs:344` repeats it across a process boundary with returns from a worker thread.
Guarantee: Releasing payload B permits reuse of B's block while an older payload A remains byte-identical and live (R2); B's reuse never touches A's block.
Check: `always` - after each B cycle, `A.to_vec()` equals the bytes captured at A's receive and no B reservation returned A's block id.
Fault/timing angle: None structural; the enabling state is reuse of a block while another block's lease is live across more than one descriptor lap.
Required faults and enabling state: At least `2 * descriptor_depth + 1` publications after A while A is held; B's block id repeats. Markers: marker:`pool.reuse_beyond_descriptor_lap`, marker:`pool.older_lease_live_during_reuse`.
Confidence: high - [evidence](evidence/released-block-reuse-preserves-held-bytes.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/pool.rs:285`; `crates/shm-transport/src/backend/ring.rs:1053`; `crates/shm-transport/src/lease.rs:308`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2338` holds A for `2*depth+1` reuses of B; `crates/shm-transport/tests/ring.rs:344` repeats it across a process boundary with returns from a worker thread.
Impact: Reuse that overlapped a live block would corrupt bytes a reader is decoding.
Open questions:

- Handoff: deterministic-simulation for a longer randomized hold/reuse schedule.

### class-allocation-conservation

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2407`, `crates/shm-transport/src/backend/ring.rs:2436`, and `crates/shm-transport/src/backend/ring.rs:2469`.
Guarantee: Each class's free, reserved, and published counts sum to its block count; an ordinary bound takes the smallest fitting class and never spills; abort and underfill return the block; a short commit retains it (KTD1).
Check: `always` - `PoolInventory::conserves` holds after every reserve, abort, commit, and reclaim, and `class_for` returns the smallest fitting class or `None`.
Fault/timing angle: Abort and underfill paths; a bound exactly at, one below, and one above each class boundary.
Required faults and enabling state: A class exhausted while a larger class has free blocks; an aborted reservation; an underfilled commit; a body of exactly `MAX_FRAME_BYTES` and of `MAX_FRAME_BYTES + 1`. Markers: marker:`pool.class_exhausted_with_larger_class_free`, marker:`pool.reservation_aborted`, marker:`pool.commit_underfilled`, marker:`pool.maximum_body_reserved`.
Confidence: high - [evidence](evidence/class-allocation-conservation.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/pool.rs:273`; `crates/shm-transport/src/backend/ring.rs:1288`; `crates/shm-transport/src/backend/ring.rs:555`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2407`, `crates/shm-transport/src/backend/ring.rs:2436`, and `crates/shm-transport/src/backend/ring.rs:2469`.
Impact: A lost or double-counted block either strands capacity forever or hands one block to two frames.
Open questions:

- Handoff: invariant-test-review for whether the inventory checks are placed after every mutation.

### completion-cell-final-owner-once

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/lease.rs:544`, `crates/shm-transport/src/lease.rs:573`, and `crates/shm-transport/src/lease.rs:588` run under Miri.
Guarantee: Each block has one completion cell; the final lease owner publishes its captured generation exactly once with Release and never lowers a newer value (KTD3).
Check: `always` - after `release` or drop, the cell holds `max(previous, generation)`, `returned` is set before publication, and a second `release` is `DuplicateRelease` with no second publication.
Fault/timing angle: Explicit release followed by drop; a late stale return after reuse; a return from another thread.
Required faults and enabling state: Explicit `release` then drop of the same lease; a lease dropped on a non-receiving thread; a stale lease returning after its block was republished. Markers: marker:`lease.explicit_release_then_drop`, marker:`lease.dropped_on_worker_thread`.
Confidence: high - [evidence](evidence/completion-cell-final-owner-once.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/lease.rs:346`; `crates/shm-transport/src/backend/retained.rs:584`; `crates/shm-transport/src/backend/retained.rs:352`.
Existing check: `crates/shm-transport/src/lease.rs:544`, `crates/shm-transport/src/lease.rs:573`, and `crates/shm-transport/src/lease.rs:588` run under Miri.
Impact: A double publication or a lowered cell could free a block twice or hide a real return.
Open questions:

- Handoff: unsafe-review for the `Send`/`Sync` justification on `Retained`.

### worker-drop-forbidden-operations

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/lease.rs:621` and `crates/shm-transport/src/backend/ring.rs:3318` assert the three observers stay unreached through saturated drops on worker threads.
Guarantee: The final drop of a lease performs no `Ring` call, allocates no completion node, waits for no slot, makes no N-API call, and mutates no free list (KTD3).
Check: `unreachable` - the three observer code points in `lease::observers` (`ring_call`, `slot_wait`, `free_list_mutation`) are never entered while `in_final_drop` is set; `unreachable` because each is a specific code location that must not execute. Completion-node allocation and the N-API boundary have no code point in this crate and are guaranteed by construction, not observed.
Fault/timing angle: Drops under class exhaustion, after endpoint exit, and from several worker threads at once.
Required faults and enabling state: Leases dropped on worker threads while the producer is `Exhausted`; leases dropped after both endpoint handles are gone. Markers: marker:`lease.drop_during_exhaustion`, marker:`lease.drop_after_endpoint_exit`.
Confidence: high - [evidence](evidence/worker-drop-forbidden-operations.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/lease.rs:378`; `crates/shm-transport/src/backend/retained.rs:586`; `crates/shm-transport/src/backend/ring.rs:1052`.
Existing check: `crates/shm-transport/src/lease.rs:621` and `crates/shm-transport/src/backend/ring.rs:3318` assert the three observers stay unreached through saturated drops on worker threads.
Impact: A drop that reached the ring or a free list would race the endpoint thread or need it alive, re-coupling lease lifetime to the endpoint.
Open questions:

- Handoff: assertion-guard owner for whether the observers should also exist in release builds.

### capacity-wake-progress

Type: liveness
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2839`, `crates/shm-transport/src/backend/ring.rs:2879`, and `two_process_exchange_holds_a_reuses_b_and_wakes_on_return` and `two_process_descriptor_consumption_wakes_a_parked_producer_without_a_return` in crates/shm-transport/tests/ring.rs; `an_armed_wait_is_rung_after_stopped_signals_ran_on_under_its_drains` and `a_reserve_wait_ends_after_a_stopped_signal_ran_on_under_its_drain` run a stopped signal on under the drain of each of the three waits, step by step on one thread; `an_expired_wait_leaves_the_event_that_no_token_announced` shows that a wait whose signaler stopped between the marker and its token ends at its deadline, and that the event stays for the next attempt; `parked_ends_exchange_every_frame_and_lose_no_wake` (three threads; one fixed schedule under Miri) and `two_process_stream_delivers_every_frame_whole_and_in_order` run into the window by chance and do not record that they did; at the client, `crates/host-runtime/src/client.rs:7643` parks the managed bridge on the capacity doorbell with ordinary headroom exhausted (the bridge reaches its capacity arm, observed through the `before_capacity_arm` hook), and shows host consumptions alone, with no inbound data or timer, admit the blocked frame: with a Pong also outstanding the first consumption wakes the bridge for a retry that stays exhausted and the second admits the frame, and `crates/host-runtime/src/client.rs:7849` lands that consumption between the bridge's exhausted attempt and its capacity arm, where no doorbell token is sent, and shows the post-arm attempt publishes the frame within 2 s of a 30 s deadline; `shared_memory_workers_have_no_periodic_polling` in crates/host-runtime/src/ring_transport.rs pins that the bridge has no reservation slice. At the native addon, `an armed capacity wait wakes the readiness callback on the peer's consumption or return alone` in packages/shm-native/tests/mechanism.ts arms `arm_capacity` (`packages/shm-native/src/lib.rs#arm_capacity`) with ordinary headroom exhausted and shows one peer consumption, and later one lease return, each delivering exactly one readiness wake through the reactor's capacity doorbell registration (`packages/shm-native/src/scheduling.rs#watch_capacity`), with no replay for a park nobody holds. At the TypeScript channel, `an arm that finds capacity already visible retries the queued head at once` and `a park is rechecked after arming so a return before the arm is not lost` in packages/opencode-plugin/src/shared/host-client/shm-frame-channel.test.ts drive `pumpPending` (`packages/opencode-plugin/src/shared/host-client/shm-frame-channel.ts:394`) through both arm outcomes against a mock addon and show the queued head publishing with no readiness callback; `a full ring queues the frame in order, holds its charge, and publishes on capacity readiness` pins that a frame queued behind a parked head does not re-arm.
Guarantee: Both capacity transitions, descriptor acknowledgement and final payload return, wake a producer parked on the capacity doorbell within the bounded `reserve_until` deadline, without incoming data or polling (KTD3).
Check: `always` - a `reserve_until` parked on exhaustion returns `Ok` before its deadline once either transition happens, with `parks >= 1` in `syscall_counters`; bounded by the test deadline, never an open-ended eventually.
Fault/timing angle: Return before arm, return after arm, a coalesced token covering both transitions, and an arm between a signal's generation bump and its look at `parked`, for an event the waiter cannot use. In that last one a signal that cleared the marker and had its token drained left the waiter parked with no marker, so no later signal woke it; the last look now asks for the marker too.
Required faults and enabling state: Producer parked (`parked != 0`) when the transition happens; a transition landing between `try_reserve` and `ParkGuard::arm`; a transition the producer cannot use (a consumption while it needs a block) signalled across `ParkGuard::arm`. Markers: marker:`pool.producer_parked_on_capacity`, marker:`pool.transition_during_arm_window`.
Confidence: high - [evidence](evidence/capacity-wake-progress.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1111`; `crates/shm-transport/src/backend/retained.rs:629`; `crates/shm-transport/src/backend/ring.rs:95`; `crates/host-runtime/src/client.rs:2721`; `packages/shm-native/src/lib.rs#arm_capacity`; `packages/opencode-plugin/src/shared/host-client/shm-frame-channel.ts:442`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2839`, `crates/shm-transport/src/backend/ring.rs:2879`, and `two_process_exchange_holds_a_reuses_b_and_wakes_on_return` and `two_process_descriptor_consumption_wakes_a_parked_producer_without_a_return` in crates/shm-transport/tests/ring.rs; `an_armed_wait_is_rung_after_stopped_signals_ran_on_under_its_drains` and `a_reserve_wait_ends_after_a_stopped_signal_ran_on_under_its_drain` run a stopped signal on under the drain of each of the three waits, step by step on one thread; `an_expired_wait_leaves_the_event_that_no_token_announced` shows that a wait whose signaler stopped between the marker and its token ends at its deadline, and that the event stays for the next attempt; `parked_ends_exchange_every_frame_and_lose_no_wake` (three threads; one fixed schedule under Miri) and `two_process_stream_delivers_every_frame_whole_and_in_order` run into the window by chance and do not record that they did; at the client, `crates/host-runtime/src/client.rs:7643` parks the managed bridge on the capacity doorbell with ordinary headroom exhausted (the bridge reaches its capacity arm, observed through the `before_capacity_arm` hook), and shows host consumptions alone, with no inbound data or timer, admit the blocked frame: with a Pong also outstanding the first consumption wakes the bridge for a retry that stays exhausted and the second admits the frame, and `crates/host-runtime/src/client.rs:7849` lands that consumption between the bridge's exhausted attempt and its capacity arm, where no doorbell token is sent, and shows the post-arm attempt publishes the frame within 2 s of a 30 s deadline; `shared_memory_workers_have_no_periodic_polling` in crates/host-runtime/src/ring_transport.rs pins that the bridge has no reservation slice. At the native addon, `an armed capacity wait wakes the readiness callback on the peer's consumption or return alone` in packages/shm-native/tests/mechanism.ts arms `arm_capacity` (`packages/shm-native/src/lib.rs#arm_capacity`) with ordinary headroom exhausted and shows one peer consumption, and later one lease return, each delivering exactly one readiness wake through the reactor's capacity doorbell registration (`packages/shm-native/src/scheduling.rs#watch_capacity`), with no replay for a park nobody holds. At the TypeScript channel, `an arm that finds capacity already visible retries the queued head at once` and `a park is rechecked after arming so a return before the arm is not lost` in packages/opencode-plugin/src/shared/host-client/shm-frame-channel.test.ts drive `pumpPending` (`packages/opencode-plugin/src/shared/host-client/shm-frame-channel.ts:394`) through both arm outcomes against a mock addon and show the queued head publishing with no readiness callback; `a full ring queues the frame in order, holds its charge, and publishes on capacity readiness` pins that a frame queued behind a parked head does not re-arm.
Impact: A lost wake leaves the producer parked to its deadline although capacity exists.
Open questions:

- Handoff: deterministic-simulation for controlled interleavings at the arm window.

### wake-failure-preserves-published-ownership

Type: safety
Reachability: default-production
Status: active
Exercised: yes - publish side: `wake_failure_after_publication_quarantines_but_leaves_the_frame_published`; consumption side: `a_failed_consumption_wake_quarantines_the_consumer_and_returns_the_block`; return side: `a_failed_return_wake_reports_wake_failed_and_keeps_the_completion`, which arms `parked`, closes the producer's doorbell end, asserts `WakeFailed` from `release`, and reads the completion cell and return flag back. All three are in `crates/shm-transport/src/backend/ring.rs`.
Guarantee: A doorbell failure after publication or consumption quarantines the handle that rang it, or surfaces as `WakeFailed` to a lease's explicit `release` caller, but never rolls back the published descriptor, the consumption, or the completion; `WouldBlock` is success (KTD3).
Check: `always` - after a failed wake, `published` still holds the new sequence or the completion cell still holds the generation, and no free-list mutation followed the failure.
Fault/timing angle: Peer doorbell end closed before the wake; a full socket buffer (`WouldBlock`).
Required faults and enabling state: `parked` set with the peer's doorbell end closed so `send` fails with `EPIPE`. Markers: marker:`pool.wake_send_failed_after_publication`, marker:`pool.wake_would_block_token_pending`.
Confidence: high - [evidence](evidence/wake-failure-preserves-published-ownership.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1365`; `crates/shm-transport/src/backend/retained.rs:628`; `crates/shm-transport/src/backend/retained.rs:648`.
Existing check: publish side: `wake_failure_after_publication_quarantines_but_leaves_the_frame_published`; consumption side: `a_failed_consumption_wake_quarantines_the_consumer_and_returns_the_block`; return side: `a_failed_return_wake_reports_wake_failed_and_keeps_the_completion`, which arms `parked`, closes the producer's doorbell end, asserts `WakeFailed` from `release`, and reads the completion cell and return flag back. All three are in `crates/shm-transport/src/backend/ring.rs`.
Impact: Rolling back a publication the peer may already hold would reuse bytes a reader is decoding.
Open questions:

- Handoff: none.

### retained-mapping-lifetime

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/lease.rs:606` (Miri) and `crates/shm-transport/src/backend/ring.rs:2815`.
Guarantee: Backing, completion cells, wake handle, and the backing charge stay alive while any lease exists; the mapping unmaps only when the last holder drops; endpoint exit refunds worker count only (KTD5).
Check: `always` - with a lease live, `Weak::upgrade` on the backing succeeds after both `Ring` handles drop and `to_vec` returns the original bytes; after the lease drops, the upgrade fails.
Fault/timing angle: Endpoint close and reconnect with a reader still holding a lease.
Required faults and enabling state: Both endpoint handles dropped while a lease is live; a late return after the drop. Markers: marker:`lease.live_after_endpoint_exit`, marker:`lease.late_return_after_endpoint_exit`.
Confidence: high - [evidence](evidence/retained-mapping-lifetime.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/lease.rs:248`; `crates/shm-transport/src/backend/retained.rs:270`; `crates/host-runtime/src/ring_transport.rs:563`.
Existing check: `crates/shm-transport/src/lease.rs:606` (Miri) and `crates/shm-transport/src/backend/ring.rs:2815`.
Impact: Unmapping under a reader is a use-after-unmap; refunding its charge early lets admission oversubscribe.
Open questions:

- Handoff: unsafe-review for the `Arc<Retained>` ownership argument.

### application-frame-interoperability

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/tests/ring.rs:74` and `crates/shm-transport/src/backend/ring.rs:2469`; application vectors stay frozen in `crates/host-runtime/tests/protocol_vectors.rs`.
Guarantee: The 20-byte header, JSON bodies, direct serializers, send outcomes, and the exact 67,108,864-byte maximum are unchanged; both directions accept one maximum frame on an admitted connection and refuse maximum-plus-one (R7).
Check: `always` - every published body of length `n <= MAX_FRAME_BYTES` is received with identical bytes and header, and `MAX_FRAME_BYTES + 1` is `BoundExceedsClass` before any block is taken.
Fault/timing angle: None; boundary values are the enabling state.
Required faults and enabling state: A body of exactly `MAX_FRAME_BYTES` in each direction on an otherwise empty connection. Markers: marker:`pool.maximum_frame_each_direction`, marker:`pool.zero_body_frame`.
Confidence: high - [evidence](evidence/application-frame-interoperability.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/pool.rs:310`; `crates/shm-transport/src/profile.rs:711`; `crates/shm-transport/src/descriptor.rs:26`.
Existing check: `crates/shm-transport/tests/ring.rs:74` and `crates/shm-transport/src/backend/ring.rs:2469`; application vectors stay frozen in `crates/host-runtime/tests/protocol_vectors.rs`.
Impact: A smaller effective maximum would break the interoperability promise of the wire contract.
Open questions:

- Handoff: none.

### sole-identifiers-before-activation

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `sole_identifier_is_the_pool_profile` in `crates/shm-transport/tests/contract.rs`, `grant_round_trips_and_rejects_every_malformation` in `crates/shm-transport/src/backend/ring.rs`, `crates/shm-transport/tests/profile.rs`, and `activation_carrying_an_unknown_field_is_refused` in `crates/host-runtime/src/setup_socket.rs`.
Guarantee: Only profile `host-payload-pool`, a 124-byte grant whose geometry and lifecycle page match the profile, and the closed setup messages are accepted; any other profile, grant length, unknown setup field, an eventfd or datagram doorbell, or a pool with traffic in flight fails before application traffic (R8, KTD8). Dated note, 2026-10-12, #989 (spec #988 A1): the descriptor-schema and layout-version clauses are invalidated; the grant and setup messages carry no version.
Check: `always` - every mismatch path returns an error before `Mapping::attach` or before `activate` commits, and no code path decodes another layout.
Fault/timing angle: None; this is fail-closed identity checking.
Required faults and enabling state: A grant of the former 126-byte layout; a setup message with an unknown field; an eventfd in a doorbell position; a non-fresh pool at attach. Markers: marker:`setup.stale_identifier_presented`, marker:`setup.wrong_doorbell_type_presented`, marker:`setup.non_fresh_pool_presented`.
Confidence: high - [evidence](evidence/sole-identifiers-before-activation.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:190`; `crates/shm-transport/src/backend/ring.rs:726`; `crates/host-runtime/src/ring_transport.rs:1816`; `packages/shm-native/src/lib.rs:306`.
Existing check: `sole_identifier_is_the_pool_profile` in `crates/shm-transport/tests/contract.rs`, `grant_round_trips_and_rejects_every_malformation` in `crates/shm-transport/src/backend/ring.rs`, `crates/shm-transport/tests/profile.rs`, and `activation_carrying_an_unknown_field_is_refused` in `crates/host-runtime/src/setup_socket.rs`.
Impact: An accepted stale identifier would decode another layout's bytes as this one's.
Open questions:

- Handoff: none.

### validated-setup-geometry

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:3223`, `crates/shm-transport/tests/ring.rs:104`, `crates/shm-transport/src/pool.rs:623`, and `crates/shm-transport/tests/fuzz_corpus.rs:92`.
Guarantee: Every block offset and capacity comes from geometry both peers validated; the grant's total must equal the computed layout; unsealed, resized, or non-regular objects are refused before mapping (KTD2).
Check: `always` - `PoolGrant::decode` accepts only a geometry `PoolGeometry::new` accepts whose layout total matches, and `Ring::attach` refuses a mapping whose lifecycle page disagrees with the grant in any field.
Fault/timing angle: Mutated grant fields; an unsealed or wrongly sized object; a lifecycle page that disagrees with the grant.
Required faults and enabling state: Each grant field mutated one at a time; an unsealed memfd of the right size; a lifecycle lane rewritten after creation. Markers: marker:`setup.grant_field_mutated`, marker:`setup.unsealed_object_presented`.
Confidence: high - [evidence](evidence/validated-setup-geometry.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:341`; `crates/shm-transport/src/backend/retained.rs:766`; `crates/shm-transport/src/backend/retained.rs:293`.
Existing check: `crates/shm-transport/src/backend/ring.rs:3223`, `crates/shm-transport/tests/ring.rs:104`, `crates/shm-transport/src/pool.rs:623`, and `crates/shm-transport/tests/fuzz_corpus.rs:92`.
Impact: A peer-supplied offset or size would let a forged descriptor address bytes outside its block.
Open questions:

- Handoff: none.

### authentication-transcript-boundary

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/setup_auth.rs` vector tests and `crates/host-runtime/src/setup_socket.rs` activation tests; carried forward unchanged from the host-runtime setup-identity catalog.
Guarantee: Grants are decoded only after the authenticated transcript verifies, and the grant carries no profile id of its own: the profile is checked by the setup layer before any grant byte is interpreted.
Check: `always` - `begin_connect` and `run_connection` verify the proof before `receive_grant`, and `PoolGrant` has no profile field.
Fault/timing angle: None new; the transcript is unchanged by this replacement.
Required faults and enabling state: A proof mismatch before the grant message. Markers: marker:`setup.proof_mismatch_before_grant`.
Confidence: medium - [evidence](evidence/authentication-transcript-boundary.md). Verified against the tree of this catalog's introducing commit: `packages/shm-native/src/setup.rs:116`; `crates/shm-transport/src/backend/ring.rs:306`.
Existing check: `crates/shm-transport/src/setup_auth.rs` vector tests and `crates/host-runtime/src/setup_socket.rs` activation tests; carried forward unchanged from the host-runtime setup-identity catalog.
Impact: A grant decoded before authentication would let an unauthenticated peer drive geometry validation.
Open questions:

- Handoff: none.

### structural-rejection-before-dispatch

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2658` forges every descriptor field, including a body length that disagrees with the header in the block (`WireHeaderMismatch`); `structural_corruption_is_rejected_before_dispatch` (`crates/host-runtime/tests/protocol_vectors.rs:453`) sends structurally illegal headers through a real ring to a running host and asserts no frame, a retired generation, and zero handler dispatches; the producer refuses a header/body mismatch before publication, so the host-level path for that shape is the transport consumer's rejection.
Guarantee: A structurally illegal descriptor, header, or body length closes the generation before any application dispatch and exposes no byte.
Check: `always` - `try_receive` returns `Err` and quarantines for every validation failure, and `receive_one` maps a header failure to `ReadClose::Corrupt` before delivering an `InboundEvent`.
Fault/timing angle: Header/body mismatch written into the block; oversized declared length.
Required faults and enabling state: A block header whose declared length differs from the descriptor's body length. Markers: marker:`pool.header_body_mismatch_in_block`, marker:`pool.oversized_body_declared`.
Confidence: high - [evidence](evidence/structural-rejection-before-dispatch.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1487`; `crates/host-runtime/src/ring_transport.rs:1216`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2658` forges every descriptor field, including a body length that disagrees with the header in the block (`WireHeaderMismatch`); `structural_corruption_is_rejected_before_dispatch` (`crates/host-runtime/tests/protocol_vectors.rs:453`) sends structurally illegal headers through a real ring to a running host and asserts no frame, a retired generation, and zero handler dispatches; the producer refuses a header/body mismatch before publication, so the host-level path for that shape is the transport consumer's rejection.
Impact: Dispatching a structurally illegal frame would let a peer steer application decoding with unchecked lengths.
Open questions:

- Handoff: none.

## Runtime and native lifetime

### shared-copy-source-access

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/lease.rs:934` and `crates/shm-transport/src/lease.rs:1179` under Miri prove same-shape access; docs/payload-pool-protocol.md section 10 states both JavaScript-writer exclusions (detach before publish and return, and the runtime's transfer prevention, with Bun 1.3.14's `none` bounded to torn bytes in a private copy) and scopes a shifted overlap to a protocol-violating peer in another process. The handoff review (unsafe-review with safe-over-unsafe, at the closing-evidence head) returned SAFETY: APPROVED-BOUNDARY: every arena access is an `AccessShape` atomic, no slice over the arena is formed, and the raw escapes are exactly `ProducerReservation::segment` and `PayloadLease::body`. Cross-process hostile writers remain outside what a test can prove.
Guarantee: Every access to shared bytes is a fixed-width atomic or an `AccessShape` copy; no `&[u8]` over the arena exists; a copy stabilizes destination bytes only, and consumers decode from private copies (R6, KTD4).
Check: `always` - `rg` over `crates/shm-transport/src` finds no `slice::from_raw_parts` over arena memory, and every raw pointer escape is one of `ProducerReservation::segment` and `PayloadLease::body`.
Fault/timing angle: A same-shape concurrent writer; a shifted overlapping writer is outside the contract and documented.
Required faults and enabling state: A writer thread storing through `copy_in` while a span is read. Markers: marker:`lease.concurrent_same_shape_writer`, marker:`lease.copy_at_every_alignment`.
Confidence: medium - [evidence](evidence/shared-copy-source-access.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/lease.rs:142`; `crates/shm-transport/src/lease.rs:188`; docs/payload-pool-protocol.md section 10.
Existing check: `crates/shm-transport/src/lease.rs:934` and `crates/shm-transport/src/lease.rs:1179` under Miri prove same-shape access; docs/payload-pool-protocol.md section 10 states both JavaScript-writer exclusions (detach before publish and return, and the runtime's transfer prevention, with Bun 1.3.14's `none` bounded to torn bytes in a private copy) and scopes a shifted overlap to a protocol-violating peer in another process. The handoff review (unsafe-review with safe-over-unsafe, at the closing-evidence head) returned SAFETY: APPROVED-BOUNDARY: every arena access is an `AccessShape` atomic, no slice over the arena is formed, and the raw escapes are exactly `ProducerReservation::segment` and `PayloadLease::body`. Cross-process hostile writers remain outside what a test can prove.
Impact: A Rust slice over peer-writable memory is undefined behavior the moment the peer writes.
Open questions: None.

### owned-lease-thread-boundary

Type: safety
Reachability: default-production
Status: active
Exercised: yes - compile-time: the `compile_fail` doctests at the top of crates/shm-transport/src/backend/ring.rs and the `assert_send::<PayloadLease>` in crates/shm-transport/src/lease.rs; runtime: `crates/shm-transport/src/lease.rs:573` and `crates/shm-transport/src/backend/ring.rs:3262`.
Guarantee: `PayloadLease` is `Send`; `Ring`, `ProducerReservation`, and `LeaseSpan` are `!Send`; `Retained` is `Send + Sync` by explicit justification (R5, KTD4).
Check: `always` - the positive and negative `Send` assertions compile as written; no other `unsafe impl Send/Sync` exists in the crate.
Fault/timing angle: None; type-level.
Required faults and enabling state: A build of the doctests. Markers: marker:`lease.moved_across_threads`.
Confidence: high - [evidence](evidence/owned-lease-thread-boundary.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:25`; `crates/shm-transport/src/backend/retained.rs:354`; `crates/shm-transport/src/lease.rs:21`.
Existing check: compile-time: the `compile_fail` doctests at the top of crates/shm-transport/src/backend/ring.rs and the `assert_send::<PayloadLease>` in crates/shm-transport/src/lease.rs; runtime: `crates/shm-transport/src/lease.rs:573` and `crates/shm-transport/src/backend/ring.rs:3262`.
Impact: A `Send` `Ring` would let two threads drive one endpoint's non-atomic ledger.
Open questions:

- Handoff: unsafe-review.

### private-decode-input-stability

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/host-runtime/src/ring_transport.rs:3660` shows a control body copied out of the ring; `InboundFrame::into_private` (`crates/host-runtime/src/frame_channel.rs:115`) copies, releases the lease, then checks the copied length against the header, and `decode_control_frame` (`crates/host-runtime/src/connection.rs:547`) parses channel-0 bodies only from that private copy. An oversized channel-0 request's lease is released before any parse or delivery (`crates/host-runtime/src/ring_transport.rs:1217-1232`) and only a `Rejected` event is delivered.
Guarantee: Rust decoding reads only stable private bytes: routed and channel-0 bodies are copied out of the lease before any parser sees them, and the lease is released after the last copy (KTD4).
Check: `always` - no control decoder or handler holds a `LeaseSpan`; the lease travels inside the `InboundFrame` through `deliver` and `lease.release()` in `into_private` precedes every parser and handler.
Fault/timing angle: A peer rewriting a published block during the copy.
Required faults and enabling state: A copy racing a peer write of the same block. Markers: marker:`host.copy_races_peer_write`.
Confidence: high - [evidence](evidence/private-decode-input-stability.md). Verified against the tree of this catalog's introducing commit: `crates/host-runtime/src/frame_channel.rs:115`; `crates/host-runtime/src/connection.rs:547`; `crates/host-runtime/src/dispatch.rs:1047`.
Existing check: `crates/host-runtime/src/ring_transport.rs:3660` shows a control body copied out of the ring; `InboundFrame::into_private` (`crates/host-runtime/src/frame_channel.rs:115`) copies, releases the lease, then checks the copied length against the header, and `decode_control_frame` (`crates/host-runtime/src/connection.rs:547`) parses channel-0 bodies only from that private copy. An oversized channel-0 request's lease is released before any parse or delivery (`crates/host-runtime/src/ring_transport.rs:1217-1232`) and only a `Rejected` event is delivered.
Impact: Decoding shared bytes would let a peer change a message under the parser.
Open questions:

- Handoff: none for this task; the Rust client copies in `try_recv_with`, and the TypeScript client decodes JSON from the lease before release and hands binary bodies to callers as quota-charged leases.

### request-conversion-completion-ownership

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `cancel_route_close_and_shutdown_wait_for_the_held_production_inbound_copy` (`crates/host-runtime/tests/dispatch.rs:1843`) holds the production copy in `dispatch_request` on its blocking thread through the test-support `inbound_copy_gate`, then delivers `Cancel`, a route `Goodbye`, or shutdown: no terminal and no shutdown completion appear while the copy is held, `host.status` reports the block outstanding, and after release the request settles as `cancelled`, the block returns, and shutdown completes (markers `host.cancel_during_barrier_held_copy`, `host.shutdown_during_held_inbound_copy`); `crates/host-runtime/src/ring_transport.rs` still holds a real `into_private` copy on the blocking barrier with the ingress charge.
Guarantee: Cancellation, route close, and shutdown cannot return a block or its charge before the barrier-held copy/decode physically completes.
Check: `always` - a lease moved into blocking work returns only after that work joins; `Cancel` observed mid-copy leaves `outstanding_returns` unchanged until the join. A pure-header body copies inline in `dispatch_request` (`crates/host-runtime/src/dispatch.rs:1047`) with no worker and nothing to read, so no window exists there; a closed route still settles it as cancelled.
Fault/timing angle: Cancel, route close, and shutdown during copy.
Required faults and enabling state: A barrier holding copy work while `Cancel` arrives. Markers: marker:`host.cancel_during_barrier_held_copy`.
Confidence: high - [evidence](evidence/request-conversion-completion-ownership.md). Verified against the tree of this catalog's introducing commit: `crates/host-runtime/src/handler.rs:617`; `crates/host-runtime/src/dispatch.rs:1047`.
Existing check: `cancel_route_close_and_shutdown_wait_for_the_held_production_inbound_copy` (`crates/host-runtime/tests/dispatch.rs:1843`) holds the production copy in `dispatch_request` on its blocking thread through the test-support `inbound_copy_gate`, then delivers `Cancel`, a route `Goodbye`, or shutdown: no terminal and no shutdown completion appear while the copy is held, `host.status` reports the block outstanding, and after release the request settles as `cancelled`, the block returns, and shutdown completes (markers `host.cancel_during_barrier_held_copy`, `host.shutdown_during_held_inbound_copy`); `crates/host-runtime/src/ring_transport.rs` still holds a real `into_private` copy on the blocking barrier with the ingress charge.
Impact: An early return would reuse a block a worker is still copying.
Open questions:

- Handoff: a test that pauses the production inbound copy under Cancel, route close, or shutdown; the barrier witness closes trackers directly and the dispatch witnesses hold work only after the copy.

### native-alias-closure-before-transfer

Type: safety
Reachability: default-production
Status: active
Exercised: yes - producer aliases detach before commit and consumer aliases detach before return; `runNativeLifecycle` in packages/shm-native/tests/runtime.ts runs on Node and on Bun 1.3.14, both of which now report the detachment capability, and asserts subarray, DataView, and Buffer aliases read zero after release; `injected detach and deletion failures quarantine the backing and conserve tokens` in packages/shm-native/tests/mechanism.ts covers a refused detach.
Guarantee: Every JavaScript alias of a block detaches before the block is published or returned; a failed detach quarantines the direction and retains the alias record (R9, KTD6).
Check: `always` - `commit_reservation` and `release` reach the ring only after `detach_all` succeeded; a detach failure calls `enter_quarantine` and keeps the entry.
Fault/timing angle: `napi_detach_arraybuffer` failure; alias survivors through `subarray`/`DataView`.
Required faults and enabling state: An external-view failpoint firing on detach; a `subarray` created before release. Markers: marker:`native.detach_failed`, marker:`native.alias_survivor_before_return`.
Confidence: medium - [evidence](evidence/native-alias-closure-before-transfer.md). Verified against the tree of this catalog's introducing commit: `packages/shm-native/src/lib.rs:354`; `packages/shm-native/src/napi_buffers.rs:149`; `packages/shm-native/src/napi_buffers.rs:248`; `packages/shm-native/tests/runtime.ts:135`.
Existing check: producer aliases detach before commit and consumer aliases detach before return; `runNativeLifecycle` in packages/shm-native/tests/runtime.ts runs on Node and on Bun 1.3.14, both of which now report the detachment capability, and asserts subarray, DataView, and Buffer aliases read zero after release; `injected detach and deletion failures quarantine the backing and conserve tokens` in packages/shm-native/tests/mechanism.ts covers a refused detach.
Impact: A live alias after return would let JavaScript write a block the peer has reused.
Open questions: None. Transfer prevention is reported, not gated: Bun 1.3.14 has no `markAsUntransferable` and reports `none`, and the detach-before-publish rule bounds an escaped alias to torn bytes on a private copy.

### partial-close-token-conservation

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `packages/shm-native/src/lib.rs:434` sweeps every alias and reports the first failure; `finish_close` retains alias-holding channels; `injected detach and deletion failures quarantine the backing and conserve tokens` in packages/shm-native/tests/mechanism.ts covers the partial sweep and the deletion failure; `runReentrantClose` in packages/shm-native/tests/runtime.ts (`:301`) closes the channel from inside its `drainOne` delivery callback and shows the delivered alias detached, the reference count unchanged, and a later release refused as already released (marker `native.reentrant_close_from_delivery`); `runEnvironmentExit` (`:360`) terminates a worker environment with and without a held alias on Node and Bun.
Guarantee: Partial close sweeps, reentrant callbacks, repeated release/close, and environment termination conserve tokens and one-shot return authority; uncertain aliases quarantine the owning backing once.
Check: `always` - every token is released or retained exactly once across a partial sweep, and a channel with any alias outstanding is never removed from the registry.
Fault/timing angle: A detach failure mid-sweep; a callback that closes the channel reentrantly.
Required faults and enabling state: Injected detach failure on the second of three aliases; a `deliver` callback calling `close`. Markers: marker:`native.partial_sweep_failure`, marker:`native.reentrant_close`.
Confidence: medium - [evidence](evidence/partial-close-token-conservation.md). Verified against the tree of this catalog's introducing commit: `packages/shm-native/src/lib.rs:408`; `packages/shm-native/src/lib.rs:1735`; `packages/shm-native/src/napi_buffers.rs:252`.
Existing check: `packages/shm-native/src/lib.rs:434` sweeps every alias and reports the first failure; `finish_close` retains alias-holding channels; `injected detach and deletion failures quarantine the backing and conserve tokens` in packages/shm-native/tests/mechanism.ts covers the partial sweep and the deletion failure; `runReentrantClose` in packages/shm-native/tests/runtime.ts (`:301`) closes the channel from inside its `drainOne` delivery callback and shows the delivered alias detached, the reference count unchanged, and a later release refused as already released (marker `native.reentrant_close_from_delivery`); `runEnvironmentExit` (`:360`) terminates a worker environment with and without a held alias on Node and Bun.
Impact: A lost token strands a block; a double return frees a newer occupant.
Open questions: None.

### environment-finalizer-confinement

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `cleanup_env` (`packages/shm-native/src/lib.rs`) makes no N-API call that needs a handle scope or JavaScript: an alias-free channel says goodbye and drops its mapping, and an alias-holding one quarantines both pools and is leaked with its charge until process exit; process-wide counters (`nativeTeardownDiagnostics`) record hook runs, channels the hook closed, channels it quarantined, and finalized views. `runEnvironmentExit` in packages/shm-native/tests/runtime.ts runs a worker on Node and on Bun 1.3.14 in three modes and asserts exit code 0, one hook run, and the counter deltas: channels closed by the worker leave nothing for the hook (0 closed, 0 quarantined), released-but-open channels are closed by the hook (2, 0), and a held view leaves one channel closed and one quarantined with its reference still counted (marker `native.environment_exit_with_aliases`); before the fix Node aborted in `napi_get_reference_value` with no handle scope. `runLateFinalizer` releases a whole class of leases and waits for the native finalizer count to rise by the class size, during the detach on Bun and at collection on Node, with no leak diagnostic, no reference change, and the class refilling exactly once. `runReferenceCreationFailure` fails reference creation after the view exists and shows the view detached without a leak diagnostic and its block returned; `detach_marking_released` (`packages/shm-native/src/napi_buffers.rs`) sets `released` before every detach because Bun runs the finalizer inside it.
Guarantee: Finalizers and cleanup hooks own only their declared context: no ring call, allocator mismatch, unwind across C, or arbitrary N-API; uncertain cleanup quarantines rather than unmapping (KTD6).
Check: `always` - `cleanup_env` never calls `Ring` methods other than `enter_quarantine`, and a final drop never reaches the N-API boundary; no observer instruments that boundary in `shm-transport`, so the check is on the addon's detach-before-return path.
Fault/timing angle: Environment teardown with aliases outstanding.
Required faults and enabling state: An environment exit while a channel holds a stranded alias. Markers: marker:`native.environment_exit_with_aliases`.
Confidence: medium - [evidence](evidence/environment-finalizer-confinement.md). Verified against the tree of this catalog's introducing commit: `packages/shm-native/src/lib.rs:494`; `crates/shm-transport/src/lease.rs:378`.
Existing check: `cleanup_env` (`packages/shm-native/src/lib.rs`) makes no N-API call that needs a handle scope or JavaScript: an alias-free channel says goodbye and drops its mapping, and an alias-holding one quarantines both pools and is leaked with its charge until process exit; process-wide counters (`nativeTeardownDiagnostics`) record hook runs, channels the hook closed, channels it quarantined, and finalized views. `runEnvironmentExit` in packages/shm-native/tests/runtime.ts runs a worker on Node and on Bun 1.3.14 in three modes and asserts exit code 0, one hook run, and the counter deltas: channels closed by the worker leave nothing for the hook (0 closed, 0 quarantined), released-but-open channels are closed by the hook (2, 0), and a held view leaves one channel closed and one quarantined with its reference still counted (marker `native.environment_exit_with_aliases`); before the fix Node aborted in `napi_get_reference_value` with no handle scope. `runLateFinalizer` releases a whole class of leases and waits for the native finalizer count to rise by the class size, during the detach on Bun and at collection on Node, with no leak diagnostic, no reference change, and the class refilling exactly once. `runReferenceCreationFailure` fails reference creation after the view exists and shows the view detached without a leak diagnostic and its block returned; `detach_marking_released` (`packages/shm-native/src/napi_buffers.rs`) sets `released` before every detach because Bun runs the finalizer inside it.
Impact: A finalizer calling N-API off-thread or unmapping under an alias is a crash or a use-after-unmap.
Open questions: None.

### response-retention-isolation

Type: safety
Reachability: default-production
Status: active
Exercised: yes - Rust client: `RingClientEndpoint::try_recv_with` (`crates/host-runtime/src/ring_transport.rs:1916`) copies each body to private bytes and releases the lease before the frame leaves the bridge, and `crates/host-runtime/tests/client.rs:498` holds response A and every B response, more than the 4 KiB class has blocks, and keeps A past close; the stream budget's refusal is covered by `exhausted_retention_cancels_only_the_saturating_stream` in crates/host-runtime/src/client.rs and the unpolled-unary budget, its refusal of a second maximum response, and its charge release by `crates/host-runtime/src/client.rs:7362`. TypeScript client: `retainBinary` (`packages/opencode-plugin/src/shared/host-client/connection.ts:1136`) charges a caller-held binary unary lease to separate per-connection byte and count quotas from delivery until the caller releases it, including after the connection closes, and `binary unary leases are charged to their own byte and count quotas until the caller releases them` in packages/opencode-plugin/src/shared/host-client/connection.test.ts refuses on each quota independently with the lease released unread, refunds exactly once, and keeps the aggregate budget untouched; stream items stay private copies (`ownedStreamCopy`). The transport side is proved by `released-block-reuse-preserves-held-bytes`.
Guarantee: A retained response A never pins B's block; retained binary responses consume a separate per-connection quota until native release; stream items are private copies.
Check: `always` - holding A leaves `descriptors_outstanding` and B's class free count unaffected by A; retained-quota refusals recover independently.
Fault/timing angle: Retention across close and reconnect.
Required faults and enabling state: A retained after its connection closes while B cycles. Markers: marker:`client.retained_response_across_close`.
Confidence: high - [evidence](evidence/response-retention-isolation.md). Verified against the tree of this catalog's introducing commit: `crates/host-runtime/src/ring_transport.rs:1916`; `crates/host-runtime/src/client.rs:477`; `packages/opencode-plugin/src/shared/host-client/connection.ts:1136`; `packages/opencode-plugin/src/shared/host-client/connection.ts:1194`.
Existing check: Rust client: `RingClientEndpoint::try_recv_with` (`crates/host-runtime/src/ring_transport.rs:1916`) copies each body to private bytes and releases the lease before the frame leaves the bridge, and `crates/host-runtime/tests/client.rs:498` holds response A and every B response, more than the 4 KiB class has blocks, and keeps A past close; the stream budget's refusal is covered by `exhausted_retention_cancels_only_the_saturating_stream` in crates/host-runtime/src/client.rs and the unpolled-unary budget, its refusal of a second maximum response, and its charge release by `crates/host-runtime/src/client.rs:7362`. TypeScript client: `retainBinary` (`packages/opencode-plugin/src/shared/host-client/connection.ts:1136`) charges a caller-held binary unary lease to separate per-connection byte and count quotas from delivery until the caller releases it, including after the connection closes, and `binary unary leases are charged to their own byte and count quotas until the caller releases them` in packages/opencode-plugin/src/shared/host-client/connection.test.ts refuses on each quota independently with the lease released unread, refunds exactly once, and keeps the aggregate budget untouched; stream items stay private copies (`ownedStreamCopy`). The transport side is proved by `released-block-reuse-preserves-held-bytes`.
Impact: Retention that pinned unrelated storage would reintroduce the FIFO coupling at the client layer.
Open questions:

- Handoff: none for this task.

## Reserves, accounting, and publication

### complete-capacity-admission

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/tests/profile.rs:261` checks the charge equals the created object size; `crates/shm-transport/tests/profile.rs:131` and `process_limits_reject_counts_above_the_committed_byte_ceiling` in crates/host-runtime/src/ring_transport.rs. On the host side, `HostLimits::checked_aggregate` (`crates/host-runtime/src/config.rs:212`) states transport, resident, and terminal ceilings as distinct checked quantities and `crates/host-runtime/src/config.rs:618` refuses an unstatable total; `host.status` exposes the aggregate (`crates/host-runtime/src/connection.rs:678`).
Guarantee: Full capacity is charged before activation from the complete layout: mapping bytes, ledger bytes, descriptors, blocks, mappings, file descriptors, wake handles, and the instance; `affordable_connections` divides the byte ceiling by the complete committed charge (KTD7).
Check: `always` - `charges().mapping_bytes == 2 * Ring::object_size()` and `ledger_bytes == 2 * ledger_bytes(geometry)` for the production profile, and every `HostLimits` field is checked in field order.
Fault/timing angle: Each limit one below the requested charge.
Required faults and enabling state: A limit tightened one unit below one connection's charge, per field. Markers: marker:`admission.limit_one_below_charge`.
Confidence: high - [evidence](evidence/complete-capacity-admission.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/profile.rs:163`; `crates/host-runtime/src/ring_transport.rs:94`; `crates/host-runtime/src/config.rs:212`; `crates/host-runtime/src/ring_transport.rs:556`.
Existing check: `crates/shm-transport/tests/profile.rs:261` checks the charge equals the created object size; `crates/shm-transport/tests/profile.rs:131` and `process_limits_reject_counts_above_the_committed_byte_ceiling` in crates/host-runtime/src/ring_transport.rs. On the host side, `HostLimits::checked_aggregate` (`crates/host-runtime/src/config.rs:212`) states transport, resident, and terminal ceilings as distinct checked quantities and `crates/host-runtime/src/config.rs:618` refuses an unstatable total; `host.status` exposes the aggregate (`crates/host-runtime/src/connection.rs:678`).
Impact: An under-charged connection oversubscribes the process ceiling.
Open questions:

- Handoff: none for this task.

### terminal-credit-follows-storage

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/host-runtime/src/ring_transport.rs:5135` publishes a terminal carrying a credit and shows the credit outstanding until `Ring::take_reclaimed` observes the block's return; `crates/host-runtime/tests/dispatch.rs:1649` admits 63 unsettled requests, refuses the 64th with `server_busy`/`terminal capacity exhausted` and zero dispatch while pending slots remain, then dispatches again only after the cancelled terminal's block is consumed.
Guarantee: One terminal credit is reserved before request admission and released only when its block returns or its generation retires, not when a callback completes.
Check: `always` - the count of admitted requests never exceeds terminal credits, and a credit is released exactly once at the physical return point.
Fault/timing angle: Cancellation and foreign retention of a terminal block; a peer return that lands between one pump's settlement scan and the same pump's reservation, so the next terminal reuses the block.
Required faults and enabling state: A cancelled request whose terminal block is still held by the peer. Markers: marker:`host.terminal_held_after_cancel`. Reuse of a returned block before the owner drains its return: `crates/shm-transport/src/backend/ring.rs:2588` shows `take_reclaimed` reporting nothing for a block reserved again since its return, and `crates/host-runtime/src/ring_transport.rs:5174` shows the credit on the reused block held until the peer releases the new publication.
Confidence: high - [evidence](evidence/terminal-credit-follows-storage.md). Verified against the tree of this catalog's introducing commit: `crates/host-runtime/src/dispatch.rs:652`; `crates/host-runtime/src/connection.rs:98`; `crates/shm-transport/src/backend/ring.rs:1657`; `crates/host-runtime/src/ring_transport.rs:1681`.
Existing check: `crates/host-runtime/src/ring_transport.rs:5135` publishes a terminal carrying a credit and shows the credit outstanding until `Ring::take_reclaimed` observes the block's return; `crates/host-runtime/tests/dispatch.rs:1649` admits 63 unsettled requests, refuses the 64th with `server_busy`/`terminal capacity exhausted` and zero dispatch while pending slots remain, then dispatches again only after the cancelled terminal's block is consumed.
Impact: A credit refunded on callback completion lets terminals exceed the reserved inventory.
Open questions:

- Handoff: none for this task.

### reserved-progress-under-data-exhaustion

Type: liveness
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2468` proves control and terminal reservations succeed while ordinary descriptor headroom is exhausted; `crates/host-runtime/src/ring_transport.rs:4922` shows the host publisher publishing an eligible Ping and an unrelated terminal past a blocked ordinary ticket with the smallest ordinary class empty, then resuming admission order as blocks return; `crates/host-runtime/src/client.rs:7643` shows the Rust client's `Pong` publishing from the control reserve while its data frame waits on ordinary headroom; at the native addon, `a pure-header control publishes from its reserve while ordinary headroom is exhausted, and a channel-0 Request does not` in packages/shm-native/tests/mechanism.ts publishes `Pong`, `Cancel`, and `Goodbye` with every ordinary descriptor outstanding, and `the pending publication queue is bounded and a liveness reply bypasses it` in packages/opencode-plugin/src/shared/host-client/shm-frame-channel.test.ts shows the TypeScript channel's `Pong` publishing past 64 waiting data frames.
Guarantee: With ordinary blocks and descriptors exhausted, eligible reserved control and terminal frames still publish within the bounded attempt, and returns still complete (R11).
Check: `always` - `try_reserve_in(Inventory::Control | Terminal, ..)` succeeds while `try_reserve_in(Ordinary, ..)` is `Exhausted`, until the reserved depth itself is full.
Fault/timing angle: Ordinary exhaustion by block class and by descriptor headroom, separately and together.
Required faults and enabling state: Ordinary descriptors at 32 outstanding; every ordinary class empty; both at once. Markers: marker:`pool.ordinary_class_and_descriptors_exhausted_together`, marker:`pool.reserved_depth_exhausted`.
Confidence: high - [evidence](evidence/reserved-progress-under-data-exhaustion.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1042`; `crates/shm-transport/src/pool.rs:31`; `crates/host-runtime/src/ring_transport.rs:1629-1630`; `packages/shm-native/src/lib.rs:1040`; `packages/opencode-plugin/src/shared/host-client/shm-frame-channel.ts:125`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2468` proves control and terminal reservations succeed while ordinary descriptor headroom is exhausted; `crates/host-runtime/src/ring_transport.rs:4922` shows the host publisher publishing an eligible Ping and an unrelated terminal past a blocked ordinary ticket with the smallest ordinary class empty, then resuming admission order as blocks return; `crates/host-runtime/src/client.rs:7643` shows the Rust client's `Pong` publishing from the control reserve while its data frame waits on ordinary headroom; at the native addon, `a pure-header control publishes from its reserve while ordinary headroom is exhausted, and a channel-0 Request does not` in packages/shm-native/tests/mechanism.ts publishes `Pong`, `Cancel`, and `Goodbye` with every ordinary descriptor outstanding, and `the pending publication queue is bounded and a liveness reply bypasses it` in packages/opencode-plugin/src/shared/host-client/shm-frame-channel.test.ts shows the TypeScript channel's `Pong` publishing past 64 waiting data frames.
Impact: A draining peer that cannot exchange controls under data backpressure never recovers.
Open questions:

- Handoff: none for this task.

### reserved-publication-order

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/host-runtime/src/ring_transport.rs:4922` checks the host publisher: a blocked ordinary head lets an eligible Ping and an unrelated terminal through, a terminal whose stream prefix is blocked waits, and Goodbye waits for every earlier frame; `crates/host-runtime/src/ring_transport.rs:5272` pins that a channel-0 Request is never a bypass control. The Rust client keeps `Cancel` and `Goodbye` behind the requests they govern on the data lane and lets only `Pong` bypass (`crates/host-runtime/src/client.rs:2884`); `a_cancel_stays_behind_the_request_it_governs` and `cancels_cannot_exhaust_the_pong_reserve` in crates/host-runtime/src/client.rs cover it, and `RingClientEndpoint::try_send_bounded` (`crates/host-runtime/src/ring_transport.rs:1848`) classifies each client frame's inventory with the same `inventory_for`. The native addon applies the same classification (`packages/shm-native/src/lib.rs:1040`) and the mechanism test above pins that a channel-0 `Request` is refused with ordinary headroom exhausted while controls publish; the TypeScript channel keeps every non-`Pong` frame in admission order behind a waiting head, admits `Cancel` and `Goodbye` from a control count that data cannot fill, and refuses a reservation while frames wait (`a full ring queues the frame in order, holds its charge, and publishes on capacity readiness` and `queued data cannot refuse a Cancel or Goodbye, and control admission has its own bound` in packages/opencode-plugin/src/shared/host-client/shm-frame-channel.test.ts).
Guarantee: Cross-class bypass preserves increasing consumer Request correlations, ordinary FIFO, per-stream data before terminal, and drain before Goodbye; a channel-0 Request is not a bypass control.
Check: `always` - the sequence of published headers per direction satisfies the four order predicates.
Fault/timing angle: A blocked ordinary ticket first in queue with eligible Ping and unrelated terminal behind it.
Required faults and enabling state: Ordinary exhaustion with a Ping and a terminal queued behind a data frame. Markers: marker:`host.bypass_eligible_frame_behind_blocked_data`.
Confidence: high - [evidence](evidence/reserved-publication-order.md). Verified against the tree of this catalog's introducing commit: docs/payload-pool-protocol.md section 11; `docs/host-wire-protocol.md:314`; `crates/host-runtime/src/ring_transport.rs:1334`; `crates/host-runtime/src/ring_transport.rs:1419`.
Existing check: `crates/host-runtime/src/ring_transport.rs:4922` checks the host publisher: a blocked ordinary head lets an eligible Ping and an unrelated terminal through, a terminal whose stream prefix is blocked waits, and Goodbye waits for every earlier frame; `crates/host-runtime/src/ring_transport.rs:5272` pins that a channel-0 Request is never a bypass control. The Rust client keeps `Cancel` and `Goodbye` behind the requests they govern on the data lane and lets only `Pong` bypass (`crates/host-runtime/src/client.rs:2884`); `a_cancel_stays_behind_the_request_it_governs` and `cancels_cannot_exhaust_the_pong_reserve` in crates/host-runtime/src/client.rs cover it, and `RingClientEndpoint::try_send_bounded` (`crates/host-runtime/src/ring_transport.rs:1848`) classifies each client frame's inventory with the same `inventory_for`. The native addon applies the same classification (`packages/shm-native/src/lib.rs:1040`) and the mechanism test above pins that a channel-0 `Request` is refused with ordinary headroom exhausted while controls publish; the TypeScript channel keeps every non-`Pong` frame in admission order behind a waiting head, admits `Cancel` and `Goodbye` from a control count that data cannot fill, and refuses a reservation while frames wait (`a full ring queues the frame in order, holds its charge, and publishes on capacity readiness` and `queued data cannot refuse a Cancel or Goodbye, and control admission has its own bound` in packages/opencode-plugin/src/shared/host-client/shm-frame-channel.test.ts).
Impact: A reordered terminal or correlation breaks the application contract.
Open questions:

- Handoff: none for this task.

### partial-setup-reclaims-only-unexposed-resources

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/tests/profile.rs:215` covers worker/backing settlement, quarantine, and uncertain retention; `a_failed_descriptor_transfer_refunds_only_unexposed_resources` (`crates/host-runtime/src/ring_transport.rs`) fails an endpoint after it duplicated its descriptors and before they reach a peer through the test-only `fail_next_descriptor_transfer`, and shows the accounting returning to its prior value and the next connection admitting under one-connection limits (marker `admission.setup_failed_before_exposure`); the exposed side, where a peer kept a mapping past the grace, stays charged in `quarantined_ring_moves_its_charges_to_the_quarantined_bucket` (`crates/host-runtime/src/ring_transport.rs:4777`); `crates/host-runtime/src/ring_transport.rs:623` refunds on a ring-creation failure; `a_charge_that_cannot_be_quarantined_leaves_no_record` in crates/host-runtime/src/ring_transport.rs refuses a quarantine through a test hook and reads the charge counted as active, with no record of the connection kept and nothing counted as released, through the peer's drop.
Guarantee: Setup failure refunds only resources proved unexposed; a quarantine-accounting failure leaves the backing charge counted forever (KTD5, KTD7).
Check: `always` - after a setup failure before the grant is sent, `snapshot().active` returns to its prior value; after a quarantine-accounting failure, `BackingAdmission::is_active()` is false and no refund occurs on drop.
Fault/timing angle: Failure after ring creation before the grant is sent; quarantine accounting failure.
Required faults and enabling state: A `DuplexRing::create` failure; a poisoned accounting lock at quarantine time. Markers: marker:`admission.setup_failed_before_exposure`, marker:`admission.quarantine_accounting_failed`.
Confidence: medium - [evidence](evidence/partial-setup-reclaims-only-unexposed-resources.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/profile.rs:642`; `crates/host-runtime/src/ring_transport.rs:698`.
Existing check: `crates/shm-transport/tests/profile.rs:215` covers worker/backing settlement, quarantine, and uncertain retention; `a_failed_descriptor_transfer_refunds_only_unexposed_resources` (`crates/host-runtime/src/ring_transport.rs`) fails an endpoint after it duplicated its descriptors and before they reach a peer through the test-only `fail_next_descriptor_transfer`, and shows the accounting returning to its prior value and the next connection admitting under one-connection limits (marker `admission.setup_failed_before_exposure`); the exposed side, where a peer kept a mapping past the grace, stays charged in `quarantined_ring_moves_its_charges_to_the_quarantined_bucket` (`crates/host-runtime/src/ring_transport.rs:4777`); `crates/host-runtime/src/ring_transport.rs:623` refunds on a ring-creation failure; `a_charge_that_cannot_be_quarantined_leaves_no_record` in crates/host-runtime/src/ring_transport.rs refuses a quarantine through a test hook and reads the charge counted as active, with no record of the connection kept and nothing counted as released, through the peer's drop.
Impact: Refunding storage a peer may have mapped lets a later connection map over it.
Open questions:

- Handoff: the last implementation task injects a descriptor-duplication failure in the combined matrix.

### bounded-refusal-and-recovery

Type: liveness
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/src/backend/ring.rs:2407` and `crates/shm-transport/tests/profile.rs:107`; `crates/host-runtime/src/ring_transport.rs:5550` shows the host names the exhausted resource in `exhaustion.by_resource`, charges nothing, and admits again after release; `crates/host-runtime/src/ring_transport.rs:5254` bounds a stalled peer by the frame deadline; `crates/host-runtime/src/client.rs:7715` shows the client's parked write expiring alone at its operation deadline and retiring the bridge at the frame deadline with nothing published, and `crates/host-runtime/src/client.rs:7071` covers the client budget's exact-fit, one-over, and overflow cases.
Guarantee: Every refusal is bounded and named by resource (class, descriptor headroom, admission field), and recovery follows the resource's own release within one reservation attempt.
Check: `always` - after the exhausting resource is released, the next `try_reserve_in` or `admit` succeeds; refusals charge nothing.
Fault/timing angle: Exhaustion of each resource in isolation.
Required faults and enabling state: One class empty; descriptor headroom full; one admission field at its limit. Markers: marker:`pool.single_resource_exhausted`, marker:`admission.field_at_limit`.
Confidence: high - [evidence](evidence/bounded-refusal-and-recovery.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1044`; `crates/shm-transport/src/profile.rs:415`; `crates/host-runtime/src/ring_transport.rs:388`.
Existing check: `crates/shm-transport/src/backend/ring.rs:2407` and `crates/shm-transport/tests/profile.rs:107`; `crates/host-runtime/src/ring_transport.rs:5550` shows the host names the exhausted resource in `exhaustion.by_resource`, charges nothing, and admits again after release; `crates/host-runtime/src/ring_transport.rs:5254` bounds a stalled peer by the frame deadline; `crates/host-runtime/src/client.rs:7715` shows the client's parked write expiring alone at its operation deadline and retiring the bridge at the frame deadline with nothing published, and `crates/host-runtime/src/client.rs:7071` covers the client budget's exact-fit, one-over, and overflow cases.
Impact: An unbounded or unrecoverable refusal is a hang the peer cannot diagnose.
Open questions:

- Handoff: none for this task; the TypeScript data queue bound (`PENDING_PUBLICATION_FRAMES`) refuses the 65th waiting data frame as `ring_full` with its charge returned, covered by `the pending publication queue is bounded and a liveness reply bypasses it`; pure-header `Cancel` and `Goodbye` wait under their own bound (`PENDING_CONTROL_FRAMES`, `PENDING_CANCEL_FRAMES`) so a data backlog cannot refuse them, and a refused `Cancel` is dropped while a refused `Goodbye` retires the channel, covered by `queued data cannot refuse a Cancel or Goodbye, and control admission has its own bound`.

### direct-serialization-commit-boundary

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/host-runtime/src/ring_transport.rs:4987` counts serializer invocations: zero while the class is exhausted, exactly one once a block is reserved; `crates/host-runtime/src/ring_transport.rs:1704` serializes through `ReservationWriter` only after reservation, and `crates/shm-transport/src/backend/ring.rs:2436` covers abort and short commit.
Guarantee: A direct serializer runs only into a reserved block whose span is the logical body bound, is never consumed without a reservation, and a short result keeps its block (KTD1).
Check: `always` - `ProducerReservation::capacity()` equals the caller's bound, `segment(0)` has that length, and an unreserved `DirectFrame` is never invoked.
Fault/timing angle: Reservation failure before serialization.
Required faults and enabling state: `reserve_until` returning `Deadline` with a `DirectFrame` queued. Markers: marker:`host.direct_frame_unreserved_on_deadline`.
Confidence: high - [evidence](evidence/direct-serialization-commit-boundary.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/ring.rs:1742`; `crates/host-runtime/src/ring_transport.rs:1749-1753`.
Existing check: `crates/host-runtime/src/ring_transport.rs:4987` counts serializer invocations: zero while the class is exhausted, exactly one once a block is reserved; `crates/host-runtime/src/ring_transport.rs:1704` serializes through `ReservationWriter` only after reservation, and `crates/shm-transport/src/backend/ring.rs:2436` covers abort and short commit.
Impact: Serializing into class slack or without a reservation would write bytes no descriptor accounts for.
Open questions:

- Handoff: none for this task.

### terminal-encoding-reserve-bound

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/shm-transport/tests/contract.rs:187` checks the 32 KiB terminal block holds 25,406 body and 25,427 frame bytes; `crates/host-runtime/src/dispatch.rs:1616` serializes the worst-escaped 128-byte code, 4,096-byte message, and `u64::MAX` retry hint and shows the frame is exactly `TERMINAL_FRAME_BYTES` (25,427) and fits the terminal class body; terminal bodies charge `HostShared::terminal_budget`, sized from `TERMINAL_RESERVED_BYTES_PER_CONNECTION`, never the ordinary egress budget.
Guarantee: The worst-escaped 128-byte code, 4,096-byte message, and maximum retry hint fit one 32 KiB terminal block unchanged, and dedicated encoding bytes never consume the maximum-frame egress floor.
Check: `always` - `terminal.body_capacity() >= 25_406` and the serializer output for the worst case is `<= 25_406` bytes.
Fault/timing angle: None; boundary arithmetic.
Required faults and enabling state: The maximum-length worst-escaped terminal serialized with ordinary egress exhausted. Markers: marker:`host.terminal_worst_case_serialized`.
Confidence: high - [evidence](evidence/terminal-encoding-reserve-bound.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/tests/contract.rs:217`; `crates/host-runtime/src/config.rs:35-36`; `crates/host-runtime/src/runtime.rs:107`.
Existing check: `crates/shm-transport/tests/contract.rs:187` checks the 32 KiB terminal block holds 25,406 body and 25,427 frame bytes; `crates/host-runtime/src/dispatch.rs:1616` serializes the worst-escaped 128-byte code, 4,096-byte message, and `u64::MAX` retry hint and shows the frame is exactly `TERMINAL_FRAME_BYTES` (25,427) and fits the terminal class body; terminal bodies charge `HostShared::terminal_budget`, sized from `TERMINAL_RESERVED_BYTES_PER_CONNECTION`, never the ordinary egress budget.
Impact: A terminal that does not fit its reserve is truncated or replaced, hiding the real error.
Open questions:

- Handoff: none for this task.

### send-outcome-no-generic-replay

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/host-runtime/src/ring_transport.rs:1974` classifies `Deadline`/`Unreserved` as zero-byte and `Reserved` as unknown; the host and Rust client deadline and restart witnesses stand; the TypeScript channel drops a waiting frame at its deadline unpublished; `a host that stops after a request was published reports outcome_unknown, and a fresh client recovers on a restarted host` in packages/opencode-plugin/src/shared/host-client/real-host.test.ts freezes a real host with `SIGSTOP`, publishes a request, kills the host, and receives `outcome_unknown`, then completes a request through a new client on a restarted host; an over-limit body is refused as `not_sent` before any charge.
Guarantee: Failure before publication is `not_sent`; failure after publication is `outcome_unknown`; no layer replays an uncertain request (R7).
Check: `always` - every `SendFailure` maps to exactly one of the two outcomes and no code path resubmits a frame after `commit` returned `Err`.
Fault/timing angle: Quarantine between the pre-commit check and `commit`.
Required faults and enabling state: A quarantine landing after `write` and before `commit`. Markers: marker:`host.quarantine_between_write_and_commit`.
Confidence: medium - [evidence](evidence/send-outcome-no-generic-replay.md). Verified against the tree of this catalog's introducing commit: `crates/host-runtime/src/ring_transport.rs:1902`; `crates/shm-transport/src/backend/ring.rs:1019`.
Existing check: `crates/host-runtime/src/ring_transport.rs:1974` classifies `Deadline`/`Unreserved` as zero-byte and `Reserved` as unknown; the host and Rust client deadline and restart witnesses stand; the TypeScript channel drops a waiting frame at its deadline unpublished; `a host that stops after a request was published reports outcome_unknown, and a fresh client recovers on a restarted host` in packages/opencode-plugin/src/shared/host-client/real-host.test.ts freezes a real host with `SIGSTOP`, publishes a request, kills the host, and receives `outcome_unknown`, then completes a request through a new client on a restarted host; an over-limit body is refused as `not_sent` before any charge.
Impact: A replayed uncertain request executes twice.
Open questions: None.

### reclamation-diagnostics-meaning

Type: safety
Reachability: default-production
Status: active
Exercised: yes - `crates/host-runtime/src/ring_transport.rs:5630` takes one snapshot of live backings, outstanding leases, and released backing bytes while the endpoint runs and again after it ends, and shows `reclamation.completed`, advanced by a direct call, leaving released backing as it was; `RingTransport::return_snapshot` (`crates/host-runtime/src/ring_transport.rs:371`) counts live backings and outstanding leases in one pass over the registry and loads the released count behind it, and `diagnostics()` reports `reclamation.meaning`, `returns`, and `exhaustion.by_resource` as distinct objects under the existing wire names; `a_quarantined_backing_is_not_counted_as_released` and `a_quarantined_charge_returns_once_the_peer_has_dropped_its_rings` in crates/host-runtime/src/ring_transport.rs read the released count at zero while the charge is quarantined and at two behind its return.
Guarantee: Diagnostics report the host's own outstanding return obligations, quarantined commitment, and backing proved released as distinct quantities; outstanding returns and released backing are sampled independently by `RingTransport::return_snapshot`, the first in one pass over the backing registry and the second behind it, but the diagnostics as a whole are not one atomic snapshot across sources; a quarantined backing is not counted as released while its charge is quarantined.
Check: `always` - `outstanding_returns` counts live leases exactly, and the host counter's meaning is corrected without changing wire names.
Fault/timing angle: A held reader across a connection generation end.
Required faults and enabling state: A generation ends while a lease is live. Markers: marker:`host.generation_ended_with_live_lease`.
Confidence: high - [evidence](evidence/reclamation-diagnostics-meaning.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/backend/retained.rs:388`; `crates/host-runtime/src/ring_transport.rs:371`; `crates/host-runtime/src/ring_transport.rs:485`.
Existing check: `crates/host-runtime/src/ring_transport.rs:5630` takes one snapshot of live backings, outstanding leases, and released backing bytes while the endpoint runs and again after it ends, and shows `reclamation.completed`, advanced by a direct call, leaving released backing as it was; `RingTransport::return_snapshot` (`crates/host-runtime/src/ring_transport.rs:371`) counts live backings and outstanding leases in one pass over the registry and loads the released count behind it, and `diagnostics()` reports `reclamation.meaning`, `returns`, and `exhaustion.by_resource` as distinct objects under the existing wire names; `a_quarantined_backing_is_not_counted_as_released` and `a_quarantined_charge_returns_once_the_peer_has_dropped_its_rings` in crates/host-runtime/src/ring_transport.rs read the released count at zero while the charge is quarantined and at two behind its return.
Impact: A counter read as released storage misleads operators about reclaimable capacity.
Open questions:

- Handoff: none for this task.

## Completion evidence

### single-replacement-surface

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `rg` over the tree finds no `SpanPlan`, `SamplePrefix`, `MADV_REMOVE`, `ReleaseSink`, `RingGrant`, `host-test-ring-v1`, or `arena_bytes` in production sources; `crates/shm-transport/tests/contract.rs:167` pins the identifiers.
Guarantee: One transport, one layout reader, one receive representation; no FIFO allocator, slot-coupled release, setup decoder, compatibility wrapper, selection flag, or legacy fixture remains (R13).
Check: `always` - the search list above returns nothing outside `docs/properties` history and this catalog.
Fault/timing angle: None.
Required faults and enabling state: A tree-wide search after every PR. Markers: marker:`gate.sole_surface_search_run`.
Confidence: high - [evidence](evidence/single-replacement-surface.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/src/arena.rs` and `backend/sample.rs` deleted; `crates/shm-transport/src/harness.rs:31`.
Existing check: `rg` over the tree finds no `SpanPlan`, `SamplePrefix`, `MADV_REMOVE`, `ReleaseSink`, `RingGrant`, `host-test-ring-v1`, or `arena_bytes` in production sources; `crates/shm-transport/tests/contract.rs:167` pins the identifiers.
Impact: A second transport or reader is an untested path a peer can select.
Open questions:

- Handoff: #548, #552, #550 rerun the sweep; the last task owns the final one.

### integration-gate-dependency-selection

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `.github/workflows/ci.yml:95` adds host-runtime to the `native` filter and `.github/workflows/ci.yml:71` adds the protocol document, which `crates/shm-transport/tests/contract.rs:364` reads.
Guarantee: Every CI gate is selected by the inputs it consumes: host-runtime changes select the native/E2E job, and the protocol document selects the transport gates that read it.
Check: `always` - each path a gate's tests read appears in that gate's filter.
Fault/timing angle: None.
Required faults and enabling state: A host-runtime-only pull request. Markers: marker:`gate.host_runtime_only_change`.
Confidence: high - [evidence](evidence/integration-gate-dependency-selection.md). Verified against the tree of this catalog's introducing commit: `.github/workflows/ci.yml:95`; `crates/shm-transport/tests/contract.rs:366`.
Existing check: `.github/workflows/ci.yml:95` adds host-runtime to the `native` filter and `.github/workflows/ci.yml:71` adds the protocol document, which `crates/shm-transport/tests/contract.rs:364` reads.
Impact: A change to a consumed input that skips its gate is an untested change.
Open questions:

- Handoff: every later PR rechecks.

### unsafe-witness-selection

Type: safety
Reachability: test-only
Status: active
Exercised: yes - the Miri step greps each required witness by name (`.github/workflows/ci.yml:653`), the Valgrind step likewise (`.github/workflows/ci.yml:701`), and the `two-process` job runs the child-process witnesses without the memcheck runner.
Guarantee: Each required unsafe witness is individually selected and reported by the Miri and Valgrind gates; two-process witnesses run separately; a nonzero aggregate count discharges nothing.
Check: `always` - the CI logs contain `test <witness> ... ok` for every listed witness.
Fault/timing angle: A module move that drops a witness from the prefix filter.
Required faults and enabling state: A renamed or moved witness. Markers: marker:`gate.witness_renamed`.
Confidence: high - [evidence](evidence/unsafe-witness-selection.md). Verified against the tree of this catalog's introducing commit: `.github/workflows/ci.yml:642`; `.github/workflows/ci.yml:734`.
Existing check: the Miri step greps each required witness by name (`.github/workflows/ci.yml:653`), the Valgrind step likewise (`.github/workflows/ci.yml:701`), and the `two-process` job runs the child-process witnesses without the memcheck runner.
Impact: An empty gate passes while proving nothing.
Open questions:

- Handoff: none.

### acceptance-artifact-provenance

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `packages/shm-native/build.rs` stamps the addon with an FNV-1a digest of the sources it is built from (`SOURCE_INPUTS` in `packages/shm-native/build.rs`: the addon, `shm-transport`, and `tokenizer` sources, manifests, and build scripts, the tokenizer's embedded assets under `crates/tokenizer/assets`, and the workspace `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `.cargo/config.toml`), `nativeArtifactIdentity` reports it as `sourceDigest`, and the capability witness (`packages/shm-native/tests/capability.ts`) recomputes the digest from the checkout (`packages/shm-native/tests/source-digest.ts`) and fails under `EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1` when they differ; a one-line source edit after the build fails it with `the loaded addon was built from other sources`.
Guarantee: Acceptance runs load a wrapper and addon built from the tested source at the current layout.
Check: `always` - in every run under `EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1`, the addon's `qualifiedTestProfile()` equals the wrapper constant and its `sourceDigest` equals the digest `packages/shm-native/tests/source-digest.ts` recomputes from the checkout; `always` because both assertions run on every claimed-target pass.
Fault/timing angle: A stale prebuilt `shm_native.node`.
Required faults and enabling state: A run against a stale artifact. Markers: marker:`gate.stale_artifact_present`.
Confidence: medium - [evidence](evidence/acceptance-artifact-provenance.md). Verified against the tree of this catalog's introducing commit: `packages/shm-native/tests/mechanism.ts:50`; `.github/workflows/ci.yml:785`; `packages/shm-native/index.ts:38`.
Existing check: `packages/shm-native/build.rs` stamps the addon with an FNV-1a digest of the sources it is built from (`SOURCE_INPUTS` in `packages/shm-native/build.rs`: the addon, `shm-transport`, and `tokenizer` sources, manifests, and build scripts, the tokenizer's embedded assets under `crates/tokenizer/assets`, and the workspace `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `.cargo/config.toml`), `nativeArtifactIdentity` reports it as `sourceDigest`, and the capability witness (`packages/shm-native/tests/capability.ts`) recomputes the digest from the checkout (`packages/shm-native/tests/source-digest.ts`) and fails under `EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1` when they differ; a one-line source edit after the build fails it with `the loaded addon was built from other sources`.
Impact: A stale artifact tests the old layout while reporting the new one.
Open questions: None.

### real-process-current-layout-witness

Type: reachability
Reachability: test-only
Status: active
Exercised: yes - `crates/shm-transport/tests/ring.rs:344` records a real cross-process exchange at layout 4; `crates/host-runtime/tests/client.rs:365` records the managed Rust client in-process; the TypeScript client over the native addon runs against a separate host process (`crates/host-runtime/examples/local_embeddings_host.rs`) in packages/opencode-plugin/src/shared/host-client/real-host.test.ts, which reads the sole profile from `host.status`, echoes a 64 MiB body in both directions byte-identical, refuses 64 MiB + 1 as `not_sent` `frame_body_too_large`, keeps a held maximum response readable after its connection closes and returns it once, observes the first generation retire and its backing release under a second client, and completes a request on a restarted host; the native CI job runs it with `EIDNARA_REQUIRE_REAL_HOST=1`; the Rust-mode E2E lane's `rust-smoke` and `rust-steady-state-byte-identity` pass through OpenCode, the plugin, and the direct-host fixture on Bun 1.3.14.
Guarantee: Every required real-process witness records current-layout activation and a completed daemon request on a supported runtime; a skip discharges nothing.
Check: `reachable` - the code point that reports a completed real exchange (`EIDNARA_SHM_CHILD_DONE`) executes in the two-process job; `reachable` because a specific code location must execute.
Fault/timing angle: None.
Required faults and enabling state: A supported runtime. Markers: marker:`gate.supported_runtime_present`.
Confidence: medium - [evidence](evidence/real-process-current-layout-witness.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/tests/ring.rs:429`; `crates/host-runtime/tests/client.rs:426`; `packages/e2e-tests/src/rust-runner/hermetic-host.ts:275`.
Existing check: `crates/shm-transport/tests/ring.rs:344` records a real cross-process exchange at layout 4; `crates/host-runtime/tests/client.rs:365` records the managed Rust client in-process; the TypeScript client over the native addon runs against a separate host process (`crates/host-runtime/examples/local_embeddings_host.rs`) in packages/opencode-plugin/src/shared/host-client/real-host.test.ts, which reads the sole profile from `host.status`, echoes a 64 MiB body in both directions byte-identical, refuses 64 MiB + 1 as `not_sent` `frame_body_too_large`, keeps a held maximum response readable after its connection closes and returns it once, observes the first generation retire and its backing release under a second client, and completes a request on a restarted host; the native CI job runs it with `EIDNARA_REQUIRE_REAL_HOST=1`; the Rust-mode E2E lane's `rust-smoke` and `rust-steady-state-byte-identity` pass through OpenCode, the plugin, and the direct-host fixture on Bun 1.3.14.
Impact: A skipped suite counted as passing hides an unexercised layout.
Open questions: None.

### malformed-fixture-valid-baseline

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `packages/shm-native/tests/mechanism.ts:1198` proves the unmutated fixture decodes before mutation cases; `crates/shm-transport/tests/fuzz_corpus.rs:78` asserts each `valid` seed is accepted.
Guarantee: Every malformed-input fixture passes unmutated under the current layout before its mutation cases count.
Check: `always` - `grantDecodes(fixture) == true` and each corpus `valid` seed is accepted.
Fault/timing angle: None.
Required faults and enabling state: A fixture built from the current geometry. Markers: marker:`gate.fixture_baseline_checked`.
Confidence: high - [evidence](evidence/malformed-fixture-valid-baseline.md). Verified against the tree of this catalog's introducing commit: `packages/shm-native/src/lib.rs:277`; `crates/shm-transport/tests/fuzz_corpus.rs:60`.
Existing check: `packages/shm-native/tests/mechanism.ts:1198` proves the unmutated fixture decodes before mutation cases; `crates/shm-transport/tests/fuzz_corpus.rs:78` asserts each `valid` seed is accepted.
Impact: A stale fixture makes every rejection assertion pass for the wrong reason.
Open questions:

- Handoff: none.

### fuzz-adapter-current-contract

Type: safety
Reachability: test-only
Status: active
Exercised: yes - `crates/shm-transport/src/harness.rs:31`, `crates/shm-transport/src/harness.rs:79`, and `provider_grant` decode the current contract; the corpus `valid` seeds decode and the dormant sample reader is deleted.
Guarantee: Fuzz adapters decode the current descriptor, grant, and completion encodings, accept at least one valid seed each, and no dormant old reader remains.
Check: `always` - `cargo check --bins` of the fuzz workspace succeeds and every `valid` seed is accepted.
Fault/timing angle: None.
Required faults and enabling state: A corpus replay. Markers: marker:`gate.fuzz_corpus_replayed`.
Confidence: high - [evidence](evidence/fuzz-adapter-current-contract.md). Verified against the tree of this catalog's introducing commit: `crates/shm-transport/fuzz/fuzz_targets/{pool_descriptor,provider_grant,payload_completion}.rs`; `crates/shm-transport/tests/fuzz_corpus.rs:80`.
Existing check: `crates/shm-transport/src/harness.rs:31`, `crates/shm-transport/src/harness.rs:79`, and `provider_grant` decode the current contract; the corpus `valid` seeds decode and the dormant sample reader is deleted.
Impact: A fuzz target that rejects everything finds nothing.
Open questions:

- Handoff: none.

### capacity-model-conservation

Type: safety
Reachability: test-only - historical model, removed from this repository.
Status: invalidated
Exercised: not yet - the model and its recorded results were removed; no current
witness exercises this model-only claim.
Guarantee: The former capacity model conserved leases, classified refusals
disjointly, and drained completely; it was sizing input, not production proof.
Check: `always` - retired model-only condition: `unfinished_after_drain == 0`
and `descriptor_refusals + sum(class_refusals) == would_block`. This is not a
current check or instruction to rerun the removed model.
Fault/timing angle: None.
Required faults and enabling state: None in the current suite. Retired marker:
`model.self_checks_run`.
Confidence: high - [evidence](evidence/capacity-model-conservation.md) confirms
retirement, not a currently exercised model guarantee.
Existing check: None; the model self-check executable no longer exists.
Impact: Historical sizing output cannot establish current model or transport
correctness. Production conservation remains covered by
`class-allocation-conservation`.
Open questions: None.

## Relationship map

- `descriptor-private-snapshot`, `validated-setup-geometry`, and
  `structural-rejection-before-dispatch` gate every byte exposure;
  `shared-copy-source-access` bounds how exposed bytes are read.
- `descriptor-capacity-independent-of-payload`,
  `released-block-reuse-preserves-held-bytes`, and
  `payload-identity-authorizes-reuse` together are R1-R2; all three depend on
  `class-allocation-conservation`.
- `completion-cell-final-owner-once`, `worker-drop-forbidden-operations`,
  `capacity-wake-progress`, and `wake-failure-preserves-published-ownership`
  are the return path (KTD3); `retained-mapping-lifetime` and
  `owned-lease-thread-boundary` are its ownership preconditions.
- The reserves group depends on `Inventory::Control` and `Inventory::Terminal`
  from this task and on the publisher selection of #548, #552, and #550.
- The completion-evidence group checks the checks; it depends on nothing in
  the transport and every transport record depends on it for its witness to
  count.
