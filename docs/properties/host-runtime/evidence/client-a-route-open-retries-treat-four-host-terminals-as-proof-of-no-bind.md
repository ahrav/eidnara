# client-a-route-open-retries-treat-four-host-terminals-as-proof-of-no-bind

## Discovery trigger

Task 3 asked whether a retry can duplicate an effect. `open_route` is the only retry
loop in the file, so it is the only place where the answer can be yes.

## Evidence trail

`crates/host-runtime/src/client.rs#open_route` holds the loop; `{ ... }` stands
for what is left out:

```
let deadline = Instant::now() + CLIENT_ROUTE_OPEN_TIMEOUT;
let body = match route_open_body(&target, &identity) { ... }; // a refused encoding returns here
let mut backoff = Duration::from_millis(25);
loop {
    let response = self
        .inner
        .unary(
            RouteHandle {
                channel: 0,
                epoch: 0,
            },
            body.clone(),
            false,
            deadline,
            None,
        )
        .await;
    match response {
        Ok(response) => { ... }
        Err(error)
            if error.outcome == SendOutcome::Terminal
                && matches!(
                    error.code.as_str(),
                    "host.unknown_module"
                        | "host.module_reloading"
                        | "host.target_unavailable"
                        | "host.module_timeout"
                )
                && Instant::now() < deadline =>
        {
            let remaining = deadline.saturating_duration_since(Instant::now());
            tokio::time::sleep(backoff.min(remaining)).await;
            backoff = (backoff * 2).min(Duration::from_millis(500));
        }
        Err(error) => return Err(error),
    }
}
```

Three things make this mostly safe:

1. The guard requires `outcome == SendOutcome::Terminal`. An `OutcomeUnknown`
   falls through to the last arm and is returned, so the client never retries a
   request whose bytes may have been delivered without a terminal. That is the
   correct application of METHOD's effect-accounting discipline and of the
   protocol's own `terminal` definition at `docs/host-wire-protocol.md:61`:
   "matching terminal frame was observed; its success or failure applies only to
   that correlation."
2. `body.clone()` means the retried request is byte-identical, and each
   iteration goes through `unary` and therefore through
   `crates/host-runtime/src/client.rs#admit`, which allocates a fresh
   correlation. So the watermark stays satisfied; see
   `client-a-no-request-frame-carries-a-non-increasing-correlation`.
3. The absolute deadline is taken ahead of the loop, is checked in the guard and
   clamps the sleep, so the loop terminates. `docs/host-wire-protocol.md:4361`
   requires exactly this: "Backoff counts the first attempt, and retry delay or
   a later stage never resets the owning deadline."

The remaining question is whether the four codes are authoritative that no route was
bound. The doc's clearest statement is in Section 8.3:

> Limit exhaustion before dispatch of a routed or control request returns terminal
> `server_busy` for that correlation, except at a connection's own bound of 32
> unsettled `host.shutdown` requests and no-dispatch rejections together, whose
> 33rd closes the connection; `target_unavailable` is reserved for route
> admission, `route.open` failures such as channel exhaustion (Section 8.2), so
> each code keeps exactly one recovery rule in Section 10.2.

`target_unavailable` is described as a route-admission failure, which implies no
bind. The document does not characterise the other three at that level of
precision, and `module_timeout` is the one whose name suggests a deadline rather
than a completed rejection. The host's code settles them for this host; see the
first question of the investigation log.

The client does have a partial mitigation for a late bind:

```
if header.ty == FrameType::Response && header.channel == 0 {
    drop(charge);
    self.release_stranded_route(
        &body,
        BindOwner::None {
            correlation: header.corr,
        },
    );
}
```

`crates/host-runtime/src/client.rs#release_stranded_route` parses the body,
drops a repeat of the bind it has recorded, retires the generation where the
bind reuses a live channel or does not advance its epoch, and otherwise sends a
best-effort route `Goodbye`, retiring the generation if that cannot be queued.
So a bind that lands after a retry moved on is reclaimed, provided the response
arrives while the generation is still live.

## Failure scenario

This scenario needs a peer that breaks Section 8.2: the host of this tree sends no
terminal for a bind whose callback is still running.

A caller calls `open_route`. Attempt 1 is answered `Error{code:"module_timeout"}`.
Suppose that is such a peer's own deadline on a module bind that is still in progress.
The client sleeps 25 ms and issues attempt 2 with a fresh correlation. Attempt 2
succeeds and returns `(7, 77)`, which the caller caches.

The module then completes attempt 1's bind. The peer emits a `Response` on `0/0`
for attempt 1's correlation, which is no longer pending.
`crates/host-runtime/src/client.rs#dispatch` finds no entry, sees a channel-0
`Response`, and calls `release_stranded_route`, which sends a route `Goodbye`
for the second handle. Net effect: one bind, one release, no leak. The
mitigation works.

Now suppose the caller's route-open deadline expires before the late response
arrives, and the caller closes the client. `retire` clears `routes` and cancels
the writer. The late `Response` either never reaches `dispatch` or reaches it
after the retirement check in
`crates/host-runtime/src/client.rs#ring_reader_loop` short-circuits the reader.
The host-side bind is not released and stays for the life of the generation,
which is already ending, so the practical leak is bounded by the generation.

The worse case is repetition. With 25 ms doubling to a 500 ms cap inside a 30-second
deadline, a caller can make roughly 60 attempts. If each `module_timeout` leaves a
bind in flight, such a peer accumulates up to 60 route and channel permits for one
`open_route` call, reclaimed only as their late responses arrive. Combined with
`client-a-live-route-handles-are-bounded-only-by-the-host`, that pushes the host
toward `target_unavailable`, which is itself a retried code, which produces more
attempts.

None of this happens with the host of this tree, which sends no error for a bind
that can still answer. This record is worded as a
dependency, not a defect: the client rests on the host's order, a bind closed
ahead of its error, and checks nothing of it itself.

## Timing windows and dependencies

Effect accounting, per METHOD. Attempted effects equal the loop's iterations.
Acknowledged failures equal the terminals its guard matches. Host-side binds
should equal one for a successful call, not the attempt count. The per-attempt
oracle is required because a leaked bind from attempt 1 and a successful bind from
attempt 2 sum to two, which an aggregate check could mistake for two legitimate
opens by two callers.

Depends on `release_stranded_route`, which is the compensating mechanism, and
therefore on the generation staying live long enough for the late response to
arrive.

## What a test must construct

1. A scripted peer that breaks the protocol: it answers the first `route.open` with
   `Error{code:"module_timeout"}`,
   then also binds a route and emits a late `Response` on `0/0` naming a second
   handle, and answers the second `route.open` normally.
2. Assert the caller received exactly one handle.
3. Count route `Goodbye` frames on `control_rx`. Exactly one should appear, for the
   stranded handle, which demonstrates the mitigation firing.
4. Then the negative case: same peer, but retire the generation before the late
   response arrives, and assert no `Goodbye` was emitted for the stranded handle.
   That establishes the mitigation's dependency on liveness.
5. Separately assert the retry guard is tight: a peer answering
   `Error{code:"server_busy"}` must not be retried, and a request whose outcome is
   `OutcomeUnknown` must not be retried. Both are absence assertions on `data_rx`
   frame counts.

`crates/host-runtime/src/client.rs#an_abandoned_control_open_releases_a_late_bound_route`
already builds most of the fixture for steps 1 through 3.

## Investigation log

### Q: Is `module_timeout` emitted only after the host proves no bind occurred?

- Sources examined: `docs/host-wire-protocol.md:4258` (the `server_busy` versus
  `target_unavailable` split and the claim that "each code keeps exactly one
  recovery rule in Section 10.2"), the loop's guard, `release_stranded_route`,
  the retry allowlist's four members, and the host's
  `crates/host-runtime/src/dispatch.rs#open_route`.
- Findings: the doc's design principle is that each code carries one recovery rule,
  which only works if each code's meaning is definite. `target_unavailable` is
  explicitly a route-admission failure. `unknown_module` and `module_reloading` are
  naturally pre-bind conditions. `module_timeout` is the outlier: a timeout is by
  construction a statement about the observer, not about the observed. Section 8.2
  releases a rejected bind ahead of its error and names no terminal for a timeout;
  it does not say that no host sends one. The
  host's code does: in `crates/host-runtime/src/dispatch.rs#open_route` a bind
  callback past its deadline is fatal to the host and is answered by no terminal,
  and a bind that the handler rejects is closed ahead of its error, whatever code
  the handler chose.
- Missing evidence: none for this host. The document leaves open which codes a
  host may send.
- Conclusion: resolved for the host of this tree, as the record of this name in
  [the catalog](../catalog.md) says: no terminal that the client retries on leaves
  a bind behind. Whether the client should rest on that order is a question of the
  contract and stays open there.

### Q: Does the client ever retry a routed request?

- Sources examined: every production call of
  `crates/host-runtime/src/client.rs#unary`: in the `open_route` loop,
  `crates/host-runtime/src/client.rs#request`,
  `crates/host-runtime/src/client.rs#host_shutdown` and
  `crates/host-runtime/src/client.rs#host_status`. Also
  `crates/host-runtime/src/client.rs#start_stream`, which does not loop.
- Findings: `open_route` is the only loop. `request` is documented "The request
  body is never replayed" and calls `unary` exactly once. `host_shutdown` and
  `host_status` call it once each.
- Missing evidence: none.
- Conclusion: resolved with answer. No application request body is ever retried by
  the client. Retry policy for application requests is the caller's, informed by
  `SendOutcome`, which is the correct division.
