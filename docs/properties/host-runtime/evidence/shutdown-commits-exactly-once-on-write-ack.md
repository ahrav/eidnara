# shutdown-commits-exactly-once-on-write-ack

## Discovery trigger

A mutual-exclusion lens over the stop linearization point: ask which single writer
may cancel the shutdown token, and whether two authenticated requesters can both
reach it. `host.shutdown` runs in a spawned per-request task. From its admission
until its answer is published it holds one permit
of its own connection's bound of 32, which the connection's no-dispatch rejections
share (`crates/host-runtime/src/connection.rs#MAX_INFLIGHT_BUSY_REJECTS`), so the
number of concurrent attempts is bounded for each connection and by the number of
connections, not by the pending permit pool.

## Evidence trail

- `crates/host-runtime/src/lifecycle.rs#ShutdownLatch` is a `Mutex<LatchPhase>`
  plus a `tokio::sync::Notify`.
  `crates/host-runtime/src/lifecycle.rs#LatchPhase` is
  `Open | ResponseInFlight | Committed`.
- In `crates/host-runtime/src/lifecycle.rs#try_own` the
  `Open -> ResponseInFlight` write happens under the lock taken on its first
  line, so exactly one caller receives `Owner`; every later caller gets `Wait`
  or `Committed` until the phase moves again.
- `crates/host-runtime/src/lifecycle.rs#CommitOnAck` is the hook.
  `crates/host-runtime/src/lifecycle.rs#acknowledge` takes `mut self`, sets
  `acknowledged`, calls `latch.commit()`, then `shutdown.cancel()`. Its `Drop`
  reopens only when `!acknowledged`. Because `acknowledge` consumes `self`, the
  two effects are exclusive per hook instance: a hook reopens or commits, never
  both.
- `crates/host-runtime/src/dispatch.rs#handle_host_shutdown` constructs the hook
  before any fallible step, and the comment above it states that intent. Each
  early return after it - retired writer or cancelled token, charge failure,
  encode failure - drops the hook and reopens.
- The same function installs the hook in the frame's `written` callback, which
  calls `commit.acknowledge()` and then gives the request's permit back.
- `crates/host-runtime/src/ring_transport.rs#try_publish` moves `written` out of
  the `OutboundFrame` by value and calls it once, after the frame's commit to
  the ring succeeded inside its deadline. A frame that never publishes drops its
  hook instead.
- `crates/host-runtime/src/dispatch.rs#handle_host_shutdown` ends by spawning a
  watchdog that cancels the generation token at the same absolute deadline,
  which retires the writer and drops a still-queued hook. This is what stops
  `ResponseInFlight` from pinning the latch forever behind a slow reader while
  the host serves. The watchdog ends once a shutdown from another source begins;
  the drain's stall rule, where an earlier frame holds egress bytes, and the
  writer's own frame deadline bound the write then, and the shutdown deadline
  bounds the drain.
- `crates/host-runtime/src/lifecycle.rs#commit` is unconditional while
  `crates/host-runtime/src/lifecycle.rs#reopen` is guarded on
  `ResponseInFlight`, so a late reopen after a commit is a no-op.
- In-crate tests:
  `crates/host-runtime/src/lifecycle.rs#latch_transitions_open_inflight_committed_and_reopens`,
  `crates/host-runtime/src/lifecycle.rs#latch_waiters_wake_on_reopen_and_commit`
  and
  `crates/host-runtime/src/lifecycle.rs#an_enabled_change_future_survives_a_pre_poll_notification`.
  Integration tests:
  `crates/host-runtime/tests/lifecycle.rs#concurrent_shutdown_requests_each_settle_exactly_once`,
  `crates/host-runtime/tests/lifecycle.rs#a_dying_requester_cannot_strand_the_stop`
  and
  `crates/host-runtime/tests/lifecycle.rs#pipelined_shutdown_requests_on_one_connection_both_settle`.

## Failure scenario

The property holds as written; the excluded scenario is a double stop.

1. Two authenticated connections send `host.shutdown`. Both tasks reach
   `crates/host-runtime/src/dispatch.rs#handle_host_shutdown`.
2. Without the mutex in `try_own`, both read `Open` and both become owners. Both
   enqueue a committing response on their own generation.
3. Both writers complete, so the `written` callback fires twice and
   `shutdown.cancel()` runs twice. Cancellation is idempotent, so the visible
   damage is not the token but the freeze in that callback executing
   against a registry a second time and two responses claiming to be the
   linearization point.
4. The real code refuses this: the loser reads `Wait`, waits on the change
   future, and on the next pass reads `Committed` and answers with its own
   correlated success without a second commit.

## Timing windows and dependencies

The exclusion window is the interval between `try_own` returning `Owner` and the
hook running or dropping, which spans a charge acquisition, an encode, a queue
admission, and a full-frame write. The one absolute deadline that
`handle_host_shutdown` takes behind the hook bounds the charge and the queue
admission, and its watchdog holds the write to it by cancelling the connection,
as the evidence trail says. The frame carries only the later deadline that its
writer gives it, so a write can still commit where the watchdog is late or has
ended. Two requesters must overlap
inside it. Nothing here needs a fault to be reachable, but reaching the
reopen-then-recommit sequence needs a pre-acknowledgement failure on the first
owner (fault class H8 or H3 in the fault map). Multi-thread scheduling (H1) is
required for the interleaving to be genuinely concurrent rather than
cooperatively ordered; all three in-crate tests are `#[tokio::test]` with the
default current-thread runtime.

## What a test must construct

A host on a multi-thread runtime, two authenticated connections, and a barrier
so both `host.shutdown` requests enter `handle_host_shutdown` before either
completes its write. Assert each correlation settles exactly once with a
parseable success, that no correlation receives two responses, and that the
handler observes exactly one `Shutdown` event. A second case must fail the first
owner before acknowledgement - discard its writer after enqueue, where
`latch_waiters_wake_on_reopen_and_commit` reopens the latch in-crate - then
assert the second requester becomes owner and commits, and that the first
requester received no response or exactly one non-committing response. A third
case should pipeline a request behind an already-committed response on one
connection to exercise the `Committed` arm.

## Investigation log

### Q: (the catalog records none) Can a hook fire after a reopen has already handed ownership to a successor?

- Sources examined: `ShutdownLatch`, `CommitOnAck`, `try_publish` and
  `handle_host_shutdown`, each cited above.
- Findings: no. A reopen originates only in the `Drop` of a hook that was not
  acknowledged, and `acknowledge` takes `self` by value, so the same instance
  cannot later run. A dropped hook is gone with the frame, and the writer calls
  `written` only for a frame whose commit to the ring succeeded. The dangerous
  ordering the catalog names - a late commit after a reopen - therefore has no
  producer, which is why the guard asymmetry between `commit` and `reopen` is
  safe rather than merely convenient.
- Missing evidence: no test drives a reopen and a successor commit concurrently;
  the in-crate test of the latch's transitions does them in sequence on one
  thread.
- Conclusion: resolved. The exclusion is structural, from ownership of the hook.
