# Outside seat h493 (explore, fields): a plan's conflict at its commit, read as optimistic concurrency control

A seat of the campaign eid-1, for the source's statement O5.4 (optional model work runs through the host's
accounting, deadlines and cancellation). This directory holds the seat's records; its findings are requests to the
campaign's lead. The branch opens no pull request.

## What the seat looked at

Capture's publication is optimistic. A claim reads the project's rows into a work's prompt, the host's model answers,
and the commit checks that each row the plan names is still the row the claim read. Where one moved, the plan is
released with `reconciliation_conflict` and the source is extracted again: a further lease and a further model call on
the host's account, while the answer in hand is dropped and the submit that carried it is answered `processed`.

A database that validates an optimistic transaction by the values it read, and a build system or an incremental
compiler that finds a changed input with an unchanged value, keep the result. The prototype does that here
(`PLAN_AGAIN_STEPS` in `crates/daemon/src/memory_capture/native.rs`): the released sources' next request is prepared at
once, and the model's part is kept where that request asks nothing new. The daemon's own part runs again on the rows
as they stand.

## Commits

- `d8a83fa5c8`: the first look, on the default branch's tip `dfaae28164` with a test file alone.
- `c610f52058`: the prototype with its three steps, the hold of the third step to the rows that a released plan named,
  and tables A to C.
- `cb4b194686`: tables D and E and the trace. Its subject names the third step's hold, which stands in `c610f52058`.

## Runs

The model of every run is a function inside the test. No run calls a model or a provider.

```text
cargo test --locked -p daemon --lib outside_h493 -- --test-threads=1                              three tests
cargo test --locked -p daemon --lib h493_ -- --ignored --nocapture --test-threads=1               the tables and the probe
H493_TRACE=1 cargo test --locked -p daemon --lib h493_trace -- --ignored --nocapture              one scenario, work by work
```

## Records

- `probe-at-the-tip-dfaae28164.txt`: two sessions repeat one stored rule; the first session is handed the same request
  twice, byte for byte.
- `tables-a-b-c-run1.txt`, `tables-a-b-c-run2.txt`: two sessions and one rule (A), three queues (B), a standing opening
  in twelve stores (C), on the default branch's road and with each step.
- `table-d-run1.txt`, `table-d-run2.txt`: every ordered pair of twelve kinds of a checkpoint, 288 scenarios. The first
  run printed eight columns, the second ten.
- `table-e-run1.txt`: one working session behind an older message that waits unread in another queue.
- `trace-two-turns-with-a-report.txt`: the one kind of scenario in which the two roads leave other rows, work by work.

## Limits

A scripted model; stores of at most 40 rules; no clock, so works and bytes are counted and no seconds; twelve kinds of
a checkpoint of the seat's own making. Steps 2 and 3 rest on more than step 1 does: that an answer does not turn on the
order of the offered rows, and that the answer for a message holds without the messages that were read beside it.

## A later record

- `probe-on-the-branch-tip-arm.txt`: the probe on the branch with the prototype's switch at 0. Its line
  `asked_at_once_a` is what a plugin's drain is told when it asks for work again at once behind the submit that
  released the source: `pending`. The drain ends there, and the source waits for the plugin's next drain.
- The daemon's library tests in one process: 5,229 passed, 10 failed, 25 ignored on the branch; 5,226 passed, 10
  failed, 18 ignored on the default branch's tip `dfaae28164`. The ten are the same tests on both, watchdog and
  deadline tests that pass when run alone.
