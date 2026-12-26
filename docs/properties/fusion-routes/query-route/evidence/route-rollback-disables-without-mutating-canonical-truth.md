# route-rollback-disables-without-mutating-canonical-truth

## Discovery trigger

The RP2.7 specification fixes the default rollback as disabling the route
while retaining canonical state; no rollback mutates canonical truth to match
a projection.

Repository: `eidnara`; base `rp27/u2-weighted-rrf` at
`6dea07f455d536eec50556116c882c8dc6a00d98`; inspected 2026-09-16. The
passages on a route whose memory is off are of #1696 and were read at its tree.

## Evidence trail

- `crates/daemon/src/query_route.rs` `set_query_route_limits(None)` clears
  the limit set; `handle_retrieval_query` answers `disabled` right after the
  binding resolves and before the budget, the pin, or any projection or
  canonical read. On a route whose memory is on, `kernel_request_behind_switch`
  acquires the store handle first, so a request during the store's `Starting`
  or unavailable phase receives that kernel `state` answer instead of
  `disabled`. On a route whose memory is off it answers `disabled` ahead of the
  store's state. Limits removed while a request waits for its embedding are seen
  behind the wait: a request that would go on to the scan answers `disabled`
  before the scan is submitted and the pin is taken.
- `crates/daemon/src/lib.rs` `HandlerCore::query_route` starts as `None`.
- `crates/daemon/tests/query_route_handler.rs` disable and re-enable
  assertions in the first two tests of the record, and the removal inside the
  wait in the third.
- `crates/daemon/tests/query_route_handler.rs#a_route_whose_memory_is_off_is_disabled_under_an_installed_limit_set`
  and
  `crates/daemon/tests/kernel_routes.rs#a_route_whose_memory_is_off_answers_the_same_where_the_store_did_not_open`.

## Failure scenario

A rollback that edits canonical rows to match a projection cannot be undone.

## Timing windows and dependencies

The daemon's store-starting window: on a route whose memory is on, the binding
answers `state` before the limit set is consulted. The tests of the limit set
run against a ready daemon. The embedding wait: the limits can be removed while a
request is in it.

## What a test must construct

- A converged family so the enabled answer is `fused`.
- Disable, then re-enable, with no data change between.
- Dense limits and a scripted embedder that still waits when the limits are
  removed, once answering inside its share, once refusing inside it and once
  outlasting it.
- A route opened while memory is off, under an installed limit set and over a
  store that did not open.

## Investigation log

### Q: Is a disabled route distinguishable from a missing one?

- Sources examined: the dispatch arm in `crates/daemon/src/lib.rs`; the
  transport's unknown-method error.
- Findings: the arm always exists; the `disabled` terminal tells a harness the
  route is known but switched off.
- Missing evidence: none.
- Conclusion: resolved with answer.
