# ring-a-admission-charge-releases-on-every-endpoint-thread-exit

## Discovery trigger

Part 1's two custody records rested on `crates/host-runtime/src/provider_recovery.rs`,
which the refactor deleted with no successor file. The lens task asks what now
owns charge release and recovery, or whether nothing does. Reading
`RingTransport::prepare_held` answers it: charge release moved onto the endpoint
OS thread and the last lease, and the one recovery is the return of a quarantined
charge when the backing registry is next read.

The evidence below was re-resolved for #1573. The first version of this file
walked an endpoint that called `Admission::release` at one place; that call is
gone, and the charge now has a worker portion and a backing portion. The catalog
record that links here still describes the first version.

## Evidence trail

**Who charges.** `RingTransport::prepare_held` calls
`self.admission.admit(&self.profile, None)` at
`crates/host-runtime/src/ring_transport.rs:529`. On failure it increments
`exhaustions`, records the refused resource, and returns `RingUnavailable`. On
success it splits the `Admission` at `ring_transport.rs:536` into a
`WorkerAdmission` and a `BackingAdmission`, and shares the second by `Arc`.

**Who owns them.** Both move into the thread closure spawned at
`ring_transport.rs:579`. `RingTransport` has no field for either. Once the
rings exist, `rings.retain_charge` (`ring_transport.rs:599`) gives
each direction's `Retained` a clone of the backing portion, so a lease that
outlives the thread keeps it.

**Who releases.** Two destructors. `WorkerAdmission`'s `Drop`
(`crates/shm-transport/src/profile.rs:597`) refunds the worker charge when the
thread ends. `BackingAdmission`'s `Drop` (`profile.rs:681`) refunds the
rest when the last clone drops, if its state is still `Active`. Both call
`AdmissionController::release` (`profile.rs:477`), which takes the
accounting lock and does a `checked_sub`. On lock poison it returns silently; on
underflow it changes nothing.

**The three exits before `run_endpoint`.** All rely on those destructors:

1. `ring_transport.rs:593` - runtime build or `DuplexRing::create`
   failure. Sends `Err(RingUnavailable)` on the init channel and returns from
   the closure.
2. `ring_transport.rs:616` - failure to duplicate the descriptors for the peer or
   the host's ends of the data doorbells. Same shape; the rings drop with their
   clones.
3. `ring_transport.rs:620` - `prepare_held` already gave up on
   the receive. Same shape.

**A fourth exit outside the closure.** `ring_transport.rs:670`: if
`std::thread::Builder::spawn` fails, the closure is dropped unrun with both
portions inside it.

**The panic path.** A panic inside `run_endpoint` unwinds into the
`catch_unwind` at `ring_transport.rs:623`. The rings are borrowed
there, not moved, so execution goes on to the same settlement as an orderly end.

**The settlement.** `await_peer_release` (`ring_transport.rs:652`) waits
up to two seconds for end-of-file on both data doorbells. If it reads it, the
drops above refund. If it does not, `BackingRegistry::quarantine`
(`ring_transport.rs:287`) keeps the host's ends of the two doorbells beside
the charge until it returns, and `BackingAdmission::quarantine` (`profile.rs:629`) moves
the charge to the quarantined total. If that accounting fails, the charge stays
active for the process lifetime (`ring_transport.rs:663`).

**What owns recovery: the registry's next read.** `provider_recovery.rs` is
gone, and `AdmissionController` has no sweeper and no timer: its only mutators
are `admit`, `release`, `quarantine`, and `return_quarantined` (`profile.rs`).
The last has one caller. `BackingRegistry::prune` (`ring_transport.rs:255`)
reads each kept pair of doorbells, and where both read end-of-file it moves the
charge back to the active total, where it refunds with the host's last lease. It
runs ahead of admission at each connect and at each `host.status` read, among
others.

## Failure scenario

A charge stranded on any path is permanent for the host incarnation. Because
`process_limits(connections)` multiplies the per-connection charge by the
connection count and refuses more than `MAX_RING_RESIDENT_BYTES` affords
(`ring_transport.rs:135`), one stranded connection's worth of pool bytes
removes one of five connection slots. The failure surfaces later, on an
unrelated connect, as `RingUnavailable`, while diagnostics still reports
`state: "healthy"` and the leak is visible only in `accounting`.

Before #1573 the quarantine was such a path: a peer that held its rings past the
two seconds kept its charge after it had ended. A peer that never drops its
rings still does, because its storage is not proved released.

A double release cannot go negative because of the `checked_sub`, but it also
cannot be detected, so it would silently free another connection's charge.
`BackingAdmission::return_quarantined` refuses a charge that is not quarantined,
so a second return of one charge changes nothing.

## Timing windows and dependencies

Between `BackingRegistry::quarantine` and `BackingAdmission::quarantine` the
registry holds a charge that is still active. A pass that reads end-of-file in
that window gets a refused return and leaves the record for the next pass, which
`a_release_read_before_the_charge_is_quarantined_returns_it_on_a_later_pass`
(`ring_transport.rs:4388`) constructs.

Dependency: `ring-a-reclamation-count-does-not-witness-charge-release` shows
that the `reclamation.completed` counter cannot be used as the oracle for this
property. The oracle has to be the accounting itself.

## What a test must construct

Per-path, with a common oracle: snapshot `accounting().active` before `prepare`,
force the path, join the endpoint thread, snapshot again, and assert equality.

- Normal exit: prepare, cancel `root`, await the `io` future, snapshot.
- `DuplexRing::create` failure: exhaust the process fd limit so shared-memory
  object creation fails.
- Descriptor-transfer failure: `fail_next_descriptor_transfer`, which
  `a_failed_descriptor_transfer_refunds_only_unexposed_resources`
  (`ring_transport.rs:5404`) uses.
- Thread-spawn failure: needs the thread limit, or injection.
- Panic in `run_endpoint`: the publish hook is an injection point in the tree.
- Quarantine and return: a peer that keeps its rings past the grace and then
  drops them, which
  `a_quarantined_charge_returns_once_the_peer_has_dropped_its_rings`
  (`ring_transport.rs:4333`) constructs.

## Investigation log

### Q: What now owns charge release and recovery, after `provider_recovery.rs`?

- Sources examined: `RingTransport::prepare_held`, `BackingRegistry`,
  `AdmissionController`, and `BackingAdmission`.
- Findings: charge release is owned by the endpoint OS thread for the worker
  portion and by the last holder of the backing for the rest. Recovery of a
  quarantined charge is owned by `BackingRegistry::prune`, on proof that the
  peer dropped its rings.
- Missing evidence: none for this question.
- Conclusion: resolved with answer.

### Q: Is a double release meant to be silent?

- Sources examined: `AdmissionController::release`, `quarantine`, and
  `return_quarantined` (`profile.rs:477`, `profile.rs:504`,
  `profile.rs:486`).
- Findings: the mutators disagree. `quarantine` and `return_quarantined` report a
  `checked_sub` underflow as `AdmissionError::ChargeUnderflow`; `release`
  swallows it. Each admission's destructor checks its own state first, so a
  double release through the safe API is not constructible, and the silent
  branch is defence-in-depth for an unreachable case.
- Missing evidence: none needed for the correctness question.
- Conclusion: resolved. It is a latent asymmetry rather than a live defect: the
  `checked_sub` guard cannot be used as a detector if a future path does
  introduce a double release.
