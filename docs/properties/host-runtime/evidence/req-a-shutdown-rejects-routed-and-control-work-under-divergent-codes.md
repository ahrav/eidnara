# req-a-shutdown-rejects-routed-and-control-work-under-divergent-codes

## Discovery trigger

Task 1 asked whether rejection is uniform across request kinds. Building the
admission map put the two shutdown checks side by side, and they answer with
different codes for the same condition.

## Evidence trail

The condition is identical at both sites, character for character.

Routed dispatch, `crates/host-runtime/src/dispatch.rs#dispatch_request`:

```
if shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled() {
    if !release_before_copy(frame, generation) {
        return;
    }
    emit_rejection(
        shared,
        generation,
        FrameId::routed(route, corr),
        CODE_SERVER_BUSY,
        "host is shutting down",
    )
    .await;
    return;
}
```

`route.open`, `crates/host-runtime/src/dispatch.rs#open_route`:

```
if shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled() {
    emit_error_terminal(
        &shared.terminal_budget,
        &generation,
        FrameId::control(corr),
        crate::control::CODE_TARGET_UNAVAILABLE,
        "host is shutting down",
    )
    .await;
    return;
}
```

Same predicate, same message, different code. Each check is the first step of its
function, so the divergence is not a different intent about *when* to
reject; it is a different choice of code.

There is a third evaluation of the same fence, and it agrees with the routed
site. The end of `dispatch_request`, after `register_dispatch` refuses:

```
let rejection = if shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled()
{
    (CODE_SERVER_BUSY, "host is shutting down")
} else {
    (
        CODE_UNKNOWN_CHANNEL,
        "no live route for this channel and epoch",
    )
};
```

And a fourth, authoritative, under the registry lock:
`crates/host-runtime/src/routing.rs#register_dispatch`,
`if !inner.accepting { return None; }`.
`crates/host-runtime/src/routing.rs#freeze_admission` sets that flag, and
`handle_host_shutdown`'s write hook sets `draining` and calls `freeze_admission`
together inside the writer task
(`crates/host-runtime/src/dispatch.rs#handle_host_shutdown`), so the commit
point and both fences come together. The writer runs the hook once it has
published the stop's response, so a client can read that response ahead of both
fences.

Protocol §10.2's two rows:

| Code | Terminal | Fresh-RPC owner and rule |
| --- | --- | --- |
| `target_unavailable` | yes | "managed SDK MAY retry `route.open` with new correlation under bounded route deadline" |
| `server_busy` | yes; host proves no handler dispatch | "managed SDK MAY retry with backoff and a new correlation under its owning request deadline" |

The `target_unavailable` rule carries no backoff obligation. The `server_busy`
rule does.

Protocol §8.3 constrains which code is admissible:

> Limit exhaustion before dispatch of a routed or control request returns
> terminal `server_busy` for that correlation, except at a connection's own bound
> of 32 unsettled `host.shutdown` requests and no-dispatch rejections together,
> whose 33rd closes the connection; `target_unavailable` is reserved for route
> admission, `route.open` failures such as channel exhaustion (Section 8.2), so
> each code keeps exactly one recovery rule in Section 10.2.

Shutdown is neither limit exhaustion nor channel exhaustion, so §8.3 does not
decide the case. §12 step 1 names `server_busy` but scopes it to "a complete,
valid routed `Request`", not to `route.open`.

## Failure scenario

1. An authenticated client sends `host.shutdown`. The commit hook fires inside
   the writer task, setting `draining` and freezing admission.
2. A second client - or the same one, pipelined - has both a routed `Request` and
   a `route.open` in flight behind that commit.
3. The routed request gets `server_busy` and, per §10.2, backs off.
4. The `route.open` gets `target_unavailable` and, per §10.2, may immediately
   retry with a new correlation inside its 30-second route deadline.
5. Each retry costs the draining host: a pending permit of the target's class
   and a `spawn_lifecycle` task, both taken in
   `crates/host-runtime/src/connection.rs#handle_control`, and a trip through
   `open_route` to the same rejection.

So the host sheds the traffic it can afford to shed and invites un-backed-off
retries of the traffic that costs it more, from exactly the clients it is trying
to drain.

Effect accounting is unaffected here - both codes are emitted terminals and both
prove no bind occurred, since exit 1 of `open_route` precedes `registry.reserve`.
The divergence is purely in the recovery rule the client applies.

## Timing windows and dependencies

The fence is checked advisorily twice per request kind and authoritatively once
under the registry lock, so the window between the advisory check and the
authoritative one is real but closed: a routed request that passes the check of
`dispatch_request` and then loses the race is caught in `register_dispatch` and
answered at the end of `dispatch_request`, which picks `server_busy`. A
`route.open` that passes the check of `open_route` and then loses the race is
caught by the `!inner.accepting` check of
`crates/host-runtime/src/routing.rs#reserve` and answered by `open_route` with
`target_unavailable` and the message "route capacity exhausted" - which is now a
*third* inconsistency, because the cause is frozen admission, not capacity.

That third case is worth stating precisely: `reserve` returns `None` for three
distinct reasons in one condition - frozen admission, a cancelled generation, or
`live >= max_routes` - and `open_route` reports all three as "route capacity
exhausted".

Dependency: `handle_host_shutdown`'s commit hook is what makes the fence
atomic with the commit point, though not with the response, which the peer can
read before the hook starts. If the hook is dropped unrun (every failure path of
`handle_host_shutdown` does drop it), `draining` is never set by that path and the
fence only engages once the later shutdown sequence stores it.

## What a test must construct

1. Start a host whose `route_gone` callback is held, and open a second connection
   and its route: the host registers no connection behind the commit. The held
   callback keeps the drain open. A handler that waits does not, since the drain
   cancels it.
2. Send `host.shutdown` and wait until the publication file is gone, which the
   shutdown sequence removes behind both fences. The `Response` is no such
   barrier.
3. On the second connection, send one routed `Request` and one `route.open`.
4. Assert the routed request's terminal code is `server_busy` and the
   `route.open`'s is `target_unavailable`, and record that both were caused by
   the same fence.
5. Separately: freeze admission without exhausting `max_routes`, send a
   `route.open`, and assert the message is "route capacity exhausted" even though
   capacity was not the cause - the third inconsistency.

`crates/host-runtime/tests/lifecycle.rs#shutdown_refuses_new_routes_and_new_routed_work`
reads both codes behind one stop and takes each as right for its request.
`crates/host-runtime/tests/routing.rs#route_capacity_exhaustion_is_refused_without_binding`
covers the genuine capacity cause only.

## Investigation log

### Q: Is the message text also part of the contract?

- Sources examined: protocol §7.4, "Error `code` is stable; `message` is
  diagnostic unless this document states exact text" (§7.1 carries the same
  sentence).
- Findings: the message is explicitly diagnostic, so "route capacity exhausted"
  for a frozen-admission cause is not a contract violation. It is still a
  misleading operator signal.
- Missing evidence: none.
- Conclusion: resolved with answer - only the code choice is a contract question;
  the message mismatch is a diagnostics-quality finding.

### Q: Which code does the protocol intend for a `route.open` during shutdown?

- Sources examined: §8.3's reservation sentence, §12 step 1, §10.2's two rows,
  §7.2.
- Findings: §8.3 reserves `target_unavailable` for route-admission failures and
  gives channel exhaustion as the example, which shutdown is not. §12 step 1
  names `server_busy` and scopes it to routed requests, explicitly saying "stop
  accepting connections and route opens" without naming a code for the latter.
  Neither section decides it.
- Missing evidence: any protocol statement covering `route.open` during
  shutdown.
- Conclusion: needs human input. The design question is whether a draining host
  wants `route.open` clients to back off (favouring `server_busy`) or to retry
  quickly against a possible successor (favouring `target_unavailable`).

### Q: Could the divergence be deliberate, with `target_unavailable` chosen so clients retry against a restarted host?

- Sources examined: the shutdown check of `open_route`; §10.2's
  `target_unavailable` row; §12's reconnect paragraph.
- Findings: no comment stands at the check. Nothing
  in the file or the doc argues for the code choice. §12 does say the client
  "MUST immediately invalidate its routes" on retirement, which suggests a fresh
  `route.open` after reconnect is expected - but that is after a reconnect, not
  an immediate retry against a draining host.
- Missing evidence: a design note or commit message explaining the code choice.
- Conclusion: unresolved, needs the author's intent. Recorded as lead 3.
