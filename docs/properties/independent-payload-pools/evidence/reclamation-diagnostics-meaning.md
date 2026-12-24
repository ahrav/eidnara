# reclamation-diagnostics-meaning

## Discovery trigger

Diagnostics report the host's own outstanding return obligations, quarantined commitment, and backing proved released as distinct quantities; outstanding returns and released backing are sampled independently by `RingTransport::return_snapshot`, the first in one pass over the backing registry and the second behind it, but the diagnostics as a whole are not one atomic snapshot across sources; a quarantined backing is not counted as released while its charge is quarantined. The specification (#524) names this record under its
acceptance section and ties it to the requirements and decisions the
`catalog.md` relationship map lists.

## Evidence trail

Resolved against the tree of #1573, 24 December 2026:

- `crates/shm-transport/src/backend/retained.rs:388`
- `crates/host-runtime/src/ring_transport.rs:348`
- `crates/host-runtime/src/ring_transport.rs:462`

Witness status: yes - `crates/host-runtime/src/ring_transport.rs:5599` takes one snapshot of live backings, outstanding leases, and released backing bytes while the endpoint runs and again after it ends, and shows `reclamation.completed`, advanced by a direct call, leaving released backing as it was; `RingTransport::return_snapshot` (`crates/host-runtime/src/ring_transport.rs:348`) counts live backings and outstanding leases in one pass over the registry and loads the released count behind it, and `diagnostics()` reports `reclamation.meaning`, `returns`, and `exhaustion.by_resource` as distinct objects under the existing wire names; `a_quarantined_backing_is_not_counted_as_released` and `a_quarantined_charge_returns_once_the_peer_has_dropped_its_rings` in crates/host-runtime/src/ring_transport.rs read the released count at zero while the charge is quarantined and at two behind its return.

## Failure scenario

A counter read as released storage misleads operators about reclaimable capacity.

## Timing windows and dependencies

A held reader across a connection generation end.

## What a test must construct

A generation ends while a lease is live.

Situation markers that must fire independently of the safety check:

- `host.generation_ended_with_live_lease`

Check semantics: `always` - `outstanding_returns` counts live leases exactly, and the host counter's meaning is corrected without changing wire names.

## Investigation log

### Q: Is the enabling state actually reached by the named witnesses at HEAD?

- Sources examined: the files listed under the evidence trail, the test names
  in `Exercised`, and the CI workflow where the record is a gate property.
- Findings: yes at the tree of this catalog's introducing commit; see `Exercised` for what each
  witness constructs and what it leaves unconstructed.
- Missing evidence: none for this task
- Conclusion: resolved with answer.
