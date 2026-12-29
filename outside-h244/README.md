# Seat h244 (outside, explore, system): the bill, in two ledgers

Campaign eid-1, 29 December 2026, default branch at `012d425fa91b` (behind pull request #2242, "Show in the status
which model calls Eidnara's daemon made"), host x86_64, release build of `direct_host_fixture` with the pinned harness
closures (OpenCode 1.19.6, the pinned Pi under Node 24.24.0), Bun 1.3.14. Every text is made up and no request left
the host. This directory holds the programs and the evidence; the findings are requests to the campaign's lead.
The one product change on this branch is the prototype named at the end.

## The programs

- `meter.mjs` (Node 24): the supplier's ledger. Five plain doors (the OpenCode harness, the Pi harness, the daemon's
  OpenCode model child, the daemon's Pi model child, a sentinel) answer every model call with a scripted model and
  write one JSON line a request: door, purpose as far as the bytes tell, model, `maxTokens`, the tokens the scripted
  model states, start, end, outcome (`answered`, `refused`, `cut_by_caller_before_answer`,
  `cut_by_caller_mid_stream`, `reset_by_meter_mid_stream`, `answered_after_stall`), when the caller left, and the
  first request of the same body where this one is a resend. A control file, read at each request, refuses, holds,
  stalls, resets or garbles a purpose, or leaves the usage out. The event-stream encoder, the purpose reading and
  the scripted answers are seat h191's (`outside-h191/meter.mjs`). One thing differs on purpose: h191's meter read
  `writableFinished` to tell whether a caller had left, and Node states that as true on an HTTP/2 stream that the
  peer reset, so that meter saw no Pi caller leave. This meter keeps its own word on who ended a stream.
- `day.ts` (Bun): a plan of typed turns through Pi or OpenCode. Without `--plan` it is the working day: forty typed
  turns in three sessions of two projects, a long session that folds twice, ten rules typed and three corrected,
  `/eidnara-aug` once, the sorting runs that the rules set off. At each `read` step it writes the second ledger
  (`ledger-<label>.json`): `session.status` of each session with its `model_usage`, the lines both plugins print from
  it (`modelUsageLines`, the plugins' own function), `/eidnara-status` as the harness gives it, the harness's own
  session totals, `status`, `diagnostics`, `memory.capture.status`.
- `plans.ts`: the short plans (one session up to one fold) with one fault each; `run-one.sh`: one run with a meter of
  its own; `ledger.ts`: both ledgers of a run side by side, with the shares.

## The evidence (`runs/`)

One directory a run, `pi-*` and `oc-*`: `meter.jsonl` (the supplier's ledger), `driver.out`, `ledger-*.json`.

- `*-day-aug`, `*-day-aug2`: the day on the tip, twice (the spread of one build against itself).
- `*-day-proto3`, `*-day-proto4`: the day on this branch's prototype, twice.
- `*-day-review`: the day with `memory_reviewer.enabled` on and the reviewer's passes run at its end (`--review`),
  on the prototype's build.
- `*-probe`, `*-refuse-1`, `*-fault-500`, `*-refuse-storm`, `*-reset-1`, `*-nousage`, `*-garbled-answer`: one fold,
  and the supplier refuses once, faults three times, refuses for 100 s, fails behind half an answer, states no usage,
  or answers what the parser cannot use.
- `*-abort-mid-fold`, `*-close-mid-fold`, `*-kill-mid-fold`, `oc-delete-mid-fold`, `*-stop-mid-fold`,
  `*-restart-mid-fold`, `*-stall-long`, `pi-stall-always`: the fold stands at the supplier while the turn is
  cancelled, the harness closed or killed, the session deleted, the daemon asked to end or killed, or nothing at all
  is done (`stall-always`: every request of the fold goes silent, on the prototype's build).
  The Pi runs of this group are the ones whose name ends in `2`: the first ones ran on the meter before its
  HTTP/2 correction and are not kept.
- `*-aug-hold`, `*-extraction-hold`, `*-day-sorting-hold`: `/eidnara-aug`, the harness's extraction and the first
  sorting call of the day held at the supplier.

- `*-r2`: every fault cell a second time, on the prototype's build (its summary, sorting and extraction paths are
  the tip's). Each gave the outcome of its first run.

Read a run with `bun outside-h244/ledger.ts outside-h244/runs/<run> [label]`.

## The prototype on this branch

One ledger in place of two: a harness says what its own extraction took in `usage` of `memory.capture.submit`, the
daemon counts the call in the project's `extraction` row of `model_usage` (`crates/daemon/src/model_usage.rs`,
`crates/daemon/src/memory_capture/native.rs`), and `/eidnara-status` of both harnesses prints the row with the lines
that pull request #2242 added. The executors report through a third argument, as seat h234's prototype does
(`eid-outside/eid-1/outside-h234-system`), so no answer's shape changes; the count itself stands in the daemon and
not in the plugin's process.
