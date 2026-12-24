# route-cleanup-waits-for-request-owned-physical-work

## Rebase status, 2026-09-13

Relocation and host-lifecycle anchors refer to the formatted working tree atop
`e451a2b4`. The rebased blocking group includes the real-host cancel, close, and
panic tests. Earlier `d6060f79` and upstream host-suite counts remain separate;
the earlier rebased full workspace has three failures despite final focused
and Bun passes. Owner-approved
limits remain recorded.

## Historical baseline, 2026-09-10

Baseline: `913234433ae36a80a6e22c6aac14c7f9aab74386`.
The [scope and provenance](../catalog.md#scope-and-provenance) apply here.
The discovery and investigation sections describe that baseline. Their source
links are pinned to it. The implementation evidence below describes the live code.

## Discovery trigger

Moving synchronous transform work off an async worker can separate waiter
cancellation from physical completion. The existing cleanup gate must survive.
The present claim concerns tracked callbacks; moving work must extend that gate.

## Evidence trail

- [dispatch.rs:873-934][fence] tracks both outer dispatch and handler callback,
  because aborting the outer task alone does not establish callback completion.
- [dispatch.rs:937-954][cancel] aborts and awaits the callback when cancellation
  wins before settling the cancelled terminal.
- [dispatch.rs:1237-1268][close] closes the tracker, waits, aborts, and waits
  again. At this baseline, failure to stop trips fatal state and returns false,
  not cleanup; the live close gate below defers such a route instead.
- [The wire contract:767-781][wire] requires best-effort cancellation and
  cleanup-gated reuse, and preserves unknown outcomes after unobserved terminals.
- [daemon/lib.rs:8138-8202][transform] invokes the transform synchronously;
  no off-worker transform completion protocol is demonstrated by this site.
- [The baseline route-close test][overlap] starts a hanging callback, sends route
  Goodbye, then checks cancellation and one cleanup callback. It is unaudited.

## Failure scenario

A detached worker survives a cancelled handler, while the route tracker becomes
empty. Cleanup removes state that worker still uses, or the channel is reused
before stale work loses access. A terminal frame does not prove quiescence.

## Timing windows and dependencies

The relevant interval runs from physical work start through release of access
to route-owned state, not merely until a JoinHandle or waiter is dropped.
Existing close budgets permit fatal refusal when work cannot stop. This record
does not promise arbitrary work completes within a new global duration.

## What a test must construct

Hold live work at a barrier, begin close, and record completion, route-gone, and
reuse independently for the full route identity. Cleanup requires no live
request-owned state access. Reconcile durable operations using existing CAS
and receipts; do not demand exactly one effect per transform or infer no effect
from cancellation. [Existing checks](../existing-checks.md#execution-lifecycle)
are unaudited, and no new physical-completion trace runs here.

## Investigation log

### Q: Who owns and joins a proposed off-worker transform?

- Sources examined: [The transform call][transform] and [host fence][fence].
- Findings: The host tracks the handler task, not an independently proposed
  worker that the handler might spawn. Current source cannot prove that design.
- Missing evidence: The worker topology, completion handoff, and cleanup witness
  are not supplied.
- Conclusion: FUTURE execution topology needs human input. Worker-specific test
  readiness is BLOCKED, not implementation-ready. Default-production reachability
  covers existing callbacks only; it does not establish an off-worker proof or
  prescribe a new route-reuse epoch mechanism.

## Request-work join evidence

Implementation base: `96709d0ef54bcfad2327878ab96e118fb8ba4969` plus the units
that precede it on the branch.
Preservation authority: [implementation ticket](https://github.com/ahrav/eidnara/issues/437)
and [parent specification](https://github.com/ahrav/eidnara/issues/350).
Join-owner decision: the host owns the join. A completion guard carried by the
request context enters blocking work in request, route, and host trackers;
the daemon keeps no per-route drain of its own.

[`RequestCtx::run_blocking`][run-blocking] is the seam. It submits the closure
to the blocking pool at the call, under [`redact_sync`][redact-sync], so a panic
on that thread reaches the redacting hook at depth one and prints the fixed
diagnostic rather than its payload. The closure's result travels back over a
one-shot channel and is handed over, or dropped when no one waits, under the
same guard, so a destructor panic in the value or in a panic payload is
redacted too; a panic surfaces to the handler as
[`BlockingWorkFailed::Panicked`][failed], a runtime stop as `RuntimeStopped`,
and an offer made once the route's fence has closed as `RouteClosing`: such
work is refused rather than run outside every join. Registration takes a route
tracker token before checking whether the fence has closed. An accepted offer
therefore holds the drain open before submitting its closure. The join itself
runs in a task of its own. [Completion tokens][work-ledgers] belong to both
the physical task's [guarded work/output carrier][work-carrier] and its observer. Worker
panics are caught inside the redaction scope and remain guarded outcomes.
If the observer disappears, disposal of the task's unobserved result or panic
payload finishes before its completion tokens are released. Successful
handoff transfers the result into a guarded channel value, then releases the
task's tokens; returned values remain owned by their receiver.
Request cancellation waits on the
[`dispatch_request` ledger][ctx-work], route close waits on the route ledger,
and shutdown waits on the existing host tracker. Dropping the observer during
secondary-runtime shutdown cannot release the physical closure's tokens.
Host-wide tokens are not abort handles, so forced shutdown cannot remove them;
the existing deferred reaper retains the handler and instance lock until drain.
A reaper that the runtime's drop cancels, or whose shutdown callback did not
return, leaves the instance lock held until the process exits.

The cancel arm aborts and joins the handler task as before and then
[closes and waits on the request ledger][cancel-join] before it settles the
cancelled terminal. Work registered before that drain completes must stop
first; subsequent submissions remain covered by route close and host shutdown,
not by the completed request drain. Route close keeps its shape: the
[close gate][close-gate-live] closes the route tracker, waits the route-close
budget, aborts the dispatch tasks, waits the budget again, and hands a route
whose work is still live to a deferred close that runs route-gone only after the
work stops; the join task is entered
in that tracker, so held blocking work, awaited or not, is inside the gate.
The abort drops the dispatch task at its wait on the request ledger, before
that task's own `settle`, so when the work then finishes inside the post-abort
budget the [route drain emits][close-fallback] `cancelled` before route-gone for
each collected pending entry whose terminal has not reached the writer
(`Settlement::queued`), including a request whose own winning settle was aborted
before queuing, which receives its terminal only when a terminal credit frees
before the deadline and otherwise stays `outcome_unknown` while the generation
keeps serving; an entry whose terminal was already queued, including
admission rejection, is left alone. Post-abort waiting and fallback emission share one
absolute deadline. Credited fallback output that misses it retires the generation.
A deferred close runs the same drain under one fresh close budget taken when its
work stops, and the same credit and retirement rules apply against that budget
([deferred-budget test][t-deferred-budget]);
logical settlement does not guarantee a received terminal on a retired link.
The host cannot stop a thread that has started, so the
seam's contract asks the work to terminate on its own or to observe the
request's [cancel signal][cancel-signal] at its safe points; the signal is an
observation-only view of the token, so a handler cannot cancel its own request
through it; work held past the budget keeps its route closing until it stops,
and forced shutdown keeps the fatal path. Captures dropped by the closure release
on its return or unwind. Captures moved into the result, including charges,
remain owned by the channel or receiver until their final owner drops them.
The counted-charge test explicitly drops its charge on the blocking thread;
it does not establish an unconditional release-on-return guarantee.
A cancelled request keeps its pending permit while its cancel arm waits.
Work entered after that arm has drained remains joined by route close and host
shutdown. Request tokens are route children, so detached cooperative work
still observes route cancellation after the pending entry is removed.

The seam covers only work submitted through it. `kernel.read` and
`kernel.chain` submit their store work through it: each runs the work as one
unit through [`read_unit`][read-unit] on the [unit runner][unit-runner] the
dispatcher hands it, under a request budget whose cancel and drop raise the
kernel interrupt. Each of the work's waits for a pooled reader polls that
interrupt, and so do the statements of the reads on the kernel's limited reader:
the tip, a page's chunks, a read by ids, scope terms, the decision payload sizes
and the decisions, the gate's outbox lag and the lookup. The daemon's
[`kernel_routes::blocking`][daemon-blocking] spawns on the process tracker
`STORE_JOBS`, which the daemon's shutdown waits for, and its
`JoinError` maps to an unavailable store; it enters neither ledger and raises
no redaction guard, and on the tree of pull request #1376 its 24 call sites in 11 files
(`commit.rs`, `egress.rs`, `eligibility.rs` and `ingest.rs` of the kernel
routes, `lib.rs`, `block_order/judging.rs`,
`contradiction_candidates/read.rs`, `memory_capture.rs`,
`memory_capture/native.rs`, `memory_reviewer/wire.rs`,
`search_lifecycle_wire.rs`) submit blocking work outside both ledgers. Some of
them run in background tasks no handler awaits (`block_order/judging.rs` and
the capture checkpoint of `memory_capture.rs`). Where a request handler awaits
one, an aborted handler drops the worker's result unread, as
[`ingest.rs`][ingest-detached] states, so route-gone can run while that worker
is live. The catalog records this as an open question for those call sites;
the `always` check holds for `run_blocking` work, the two read routes among
it, and not yet for the other call sites.

The [test handler modes][t-hold] run a closure that waits on a condition
variable and drops a counted resident charge when released, or panics while
holding one. The [cancel test][t-cancel] cancels the request while the closure
is held, sees no terminal for three hundred milliseconds and no charge
released, releases the closure, then sees one `cancelled` terminal, one charge
release, no second terminal, and a served request on the same route. The
[route-close test][t-close] sends `Goodbye` while the closure is held, sees no
terminal, no route-gone and no release, releases, then sees the `cancelled`
terminal, exactly one route-gone, and one release. The [detached test][t-detached]
has the handler answer without awaiting its work, and shows route-gone waiting
for release despite the earlier response. The
[budget test][t-fatal] uses paused time, observes dispatch abort, and retains
a completion token through both close windows; the route defers its close
with the fatal latch clear, and releasing the token yields one `cancelled`
terminal and a released channel. The [late-release test][t-late] observes the dispatch future's
drop signal before releasing that token, then checks one cancelled terminal.
These replace sleep-based phase assumptions. Separate integration tests hold
real blocking threads and check cancellation, route cleanup, and instance
exclusion. The
[panic test][t-panic] shows a panic inside the closure settling as one
`internal_error` terminal with the held charge released once, and the
[stderr test][t-stderr] re-runs the binary as a child that panics inside the
closure with the canary payload and shows stderr carrying the fixed
diagnostic, not the canary, with an unrelated panic still reaching the prior
hook.

### Focused execution, 2026-09-12

`cargo test --locked -p host-runtime --all-features` passed the crate suites,
including 400 library tests, 28 dispatch tests, and eight doctests. Tests that
require external runtimes remain ignored. The close-phase unit tests use paused
Tokio time and an abort-drop signal; they do not claim to execute real blocking
threads. Separate integration tests exercise held physical work and instance
exclusion.

[run-blocking]: ../../../../crates/host-runtime/src/handler.rs#L619
[work-ledgers]: ../../../../crates/host-runtime/src/handler.rs#L458-L462
[work-carrier]: ../../../../crates/host-runtime/src/handler.rs#L663-L676
[failed]: ../../../../crates/host-runtime/src/handler.rs#L467-L475
[cancel-signal]: ../../../../crates/host-runtime/src/handler.rs#L502-L537
[redact-sync]: ../../../../crates/host-runtime/src/panic_boundary.rs#L52
[ctx-work]: ../../../../crates/host-runtime/src/dispatch.rs#L1087-L1091
[cancel-join]: ../../../../crates/host-runtime/src/dispatch.rs#L1194
[close-gate-live]: ../../../../crates/host-runtime/src/dispatch.rs#L1466-L1649
[close-fallback]: ../../../../crates/host-runtime/src/dispatch.rs#L1524-L1592
[daemon-blocking]: ../../../../crates/daemon/src/kernel_routes/mod.rs#L539-L550
[read-unit]: ../../../../crates/daemon/src/kernel_routes/mod.rs#L567-L592
[ingest-detached]: ../../../../crates/daemon/src/kernel_routes/ingest.rs#L809-L812
[t-hold]: ../../../../crates/host-runtime/tests/support/mod.rs#L679-L743
[t-cancel]: ../../../../crates/host-runtime/tests/dispatch.rs#L748-L800
[t-close]: ../../../../crates/host-runtime/tests/dispatch.rs#L804-L836
[t-detached]: ../../../../crates/host-runtime/tests/dispatch.rs#L840-L868
[t-fatal]: ../../../../crates/host-runtime/src/runtime/close_tests.rs#L224-L280
[t-deferred-budget]: ../../../../crates/host-runtime/src/runtime/close_tests.rs#L826-L859
[t-late]: ../../../../crates/host-runtime/src/runtime/close_tests.rs#L194-L222
[t-panic]: ../../../../crates/host-runtime/tests/dispatch.rs#L873-L908
[t-stderr]: ../../../../crates/host-runtime/tests/dispatch.rs#L633-L636

[fence]: https://github.com/ahrav/eidnara/blob/9132344/crates/host-runtime/src/dispatch.rs#L873-L934
[cancel]: https://github.com/ahrav/eidnara/blob/9132344/crates/host-runtime/src/dispatch.rs#L937-L954
[close]: https://github.com/ahrav/eidnara/blob/9132344/crates/host-runtime/src/dispatch.rs#L1237-L1268
[wire]: https://github.com/ahrav/eidnara/blob/9132344/docs/host-wire-protocol.md#L765-L781
[transform]: https://github.com/ahrav/eidnara/blob/9132344/crates/daemon/src/lib.rs#L8138-L8202
[overlap]: https://github.com/ahrav/eidnara/blob/9132344/crates/host-runtime/tests/dispatch.rs#L832-L887

## Implementation evidence, 2026-09-13

[#438](https://github.com/ahrav/eidnara/issues/438) places production transform
units through [the RequestCtx runner][unit-runner]. The original receipt belongs
to `d6060f79`, developed over `f2c8eab0` and implementation base `96709d0e`.
Relocation anchors now describe the formatted working tree atop `e451a2b4`.
The first unit owns pre-transform work, commit, lineage insertion, guidance-pin
removal, history_summarizer preparation, and ordinary settlement. Emergency95 waits run
on the async side, with later rerun and settlement units joined through the
same host seam. An inline history_summarizer follow-up's rerun and settlement share one
unit. The daemon adds no second route drain.

The [real-host interruption tests][host-unit-tests] run `Handler::handle`, not
only a synthetic blocking callback. They observe the real commit before cancel
or close at `after_transform_commit`, hold the worker, and prove that binding
cleanup, server Error
publication, and scratch release wait for unit completion. Route-gone records
the available unit count before unbinding, and the publication hook records it
when sending the Error frame. Both callbacks send observations to the test,
which asserts that all four permits are available outside the callbacks.
Each one-shot captures an available-permit measurement for one exercised
callback, not the number of invocations; this does not detect duplicate callbacks.
The read-only ingress observer checks baseline minus held body bytes at the
post-commit gate and exact baseline return after publication or route-gone;
raw ingress need not outlive handler abort because units retain decoded values.
The fixture uses a two-second close budget, five-second shutdown deadline, and
ten-second watchdog, not a measured production-duration bound. Explicit client cancel
locally drops its pending receiver: its publication hook observes a server
Error, not a decoded `cancelled` code. The older raw host-runtime tests above
remain the separate exact-code oracle. The [panic parent and child][unit-panic]
check redaction, wire `host.internal_error`, and cleanup after a real transform
commit. [The focused receipt][receipt] records execution with adequacy unaudited.

### Q: May a unit exceed the close budget or commit before cancellation settles?

- Sources examined: [The host join contract][run-blocking], [the close gate][close-gate-live],
  [unit cancellation and settlement][unit-lifecycle], and the owner's explicit
  approval on 2026-09-13.
- Findings: The owner accepted, on 2026-09-13, that physical work may outlast
  the close budget. Route close now defers route-gone until that work stops;
  fatal shutdown remains the outcome on forced shutdown and past
  `MAX_DEFERRED_WORK`. Started blocking work cannot be forcibly
  stopped; a full-cap paged request or slow disk can delay process exit. The
  owner also accepts late cancellation after a durable commit. A later
  Emergency95 unit may skip its work when it sees cancellation; derived caches
  are recomputed and unfinished snapshot generations are superseded.
- Missing evidence: Full-cap paged and slow-disk durations are unmeasured. The
  shortened-budget host test is not a production-duration bound. Reopening a
  store is not a power-loss test. These approvals do not mean all cases passed.
- Conclusion: Both policy questions are resolved by explicit owner approval.
  E1 remains partial across the daemon: [kernel_routes::blocking][daemon-blocking]
  still bypasses the request ledger and worker redaction. Its migration or
  acceptance remains unresolved; #438 does not establish a global E1 guarantee.

[unit-runner]: ../../../../crates/daemon/src/transform_unit.rs#L25-L51
[unit-lifecycle]: ../../../../crates/daemon/src/lib.rs#L9878-L10025
[host-unit-tests]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L302-L429
[unit-panic]: ../../../../crates/daemon/src/transform_unit/host_tests.rs#L464-L529
[receipt]: ../existing-checks.md#transform-unit-execution-receipt-2026-09-13
