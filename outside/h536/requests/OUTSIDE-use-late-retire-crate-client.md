OUTSIDE use: the late retire of `OUTSIDE-use-late-retire`, run with the repository's own client in the host's place: its drop and its `close` kill the gateway, and the reference stands (2 of 2)

## What I need

Nothing. This is an outside seat's finding for the lead; it adds two runs to `OUTSIDE-use-late-retire` and changes nothing in it.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5. The finding `OUTSIDE-use-late-retire` said from the code (`crates/portable-contract/src/client.rs` lines 649 to 659 and 672 to 683) that a host on `Client::spawn` ends a gateway by a kill. These two runs show it. Build: the default branch at `309d646ecdf9702a415cdeee5d98edc3dca507e3`, the same release gateway and data root; the host is a program of 120 lines in Rust on `portable_contract::Client` (`outside/h536/lateclient/src/main.rs` on my branch), built with `cargo build --release` outside the workspace.

Command, once with `drop` and once with `close`:

```
env -i PATH=/usr/bin:/bin HOME=… XDG_CONFIG_HOME=… XDG_DATA_HOME=… target/release/h536-lateclient <workspace> <pid file> drop|close <eidnara-host>
```

Output with `drop` (`records/L2r-crate-client-drop.out`):

```
refer order 1 on A -> {"request_id":"c2","outcome":"written","key":"docs/plan-7","revision":7}
SIGSTOP to gateway A (pid 19009) -> true
retire on A (deadline_ms 1000) -> the client's own unavailable
the client of A is dropped
same retire on B -> {"request_id":"c5","outcome":"written","key":"docs/plan-7","revision":7}
refer order 2 on B -> {"request_id":"c6","outcome":"written","key":"docs/plan-7","revision":7}
SIGCONT to the pid of gateway A -> false (false: no such process)
Find on B 1.5 s later -> {"request_id":"c7","results":[{"source":"host_references","key":"docs/plan-7","revision":7}],"sources":[{"source":"host_references","outcome":"complete","freshness":"stale"}]}
```

With `close` the fourth line reads `Client::close(200 ms) of A -> None` and the others are equal: `close` returns no exit status because it killed a gateway that had not exited within its wait. In both runs the stopped gateway is gone before the host's next line, so the late `retire` is never taken up and the reference of order 2 stands.

So the two clients of one document part here: the crate's client is the row L2c of the first finding (10 of 10 stand), and a client written from `docs/portable-contract.md` alone, which ends a gateway by "closing the gateway's input" (line 1433), is the row L2b (0 of 10 stand). The sentence that I proposed there for the client rule is what the crate already does.

What these runs do not show: a host on the crate's client that keeps the client of gateway A alive while it opens gateway B (a host with several gateways at once) was not run; by the first finding's row L2 it would lose the reference.
