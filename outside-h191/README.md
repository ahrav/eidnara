# Seat h191 (outside, explore, fields): what a session with memory costs, counted twice

Campaign eid-1, 28 December 2026, default branch at `f7e41e8be`, host x86_64. Nothing here is product code but
the three prototypes named at the end. The findings are requests to the campaign's lead; this directory holds the
programs and the evidence behind them.

## The programs

- `meter.mjs` (Node 24): the count taken outside the product. One process with a proxy door (CONNECT to
  `bedrock-runtime.<region>.amazonaws.com` is ended over TLS with a certificate of the seat's own and answered by a
  scripted model; every other host and every plain proxy request gets 403 and a log line) and plain doors for the
  places where the repository's test scaffolding takes a base URL (`main-*` for a harness's own calls, `closure-*` for
  the daemon's model children, `provider-h2` behind the comparison's gateways). Each request is one JSON line: door,
  purpose as far as the bytes tell, request bytes and their SHA-256, cache points, what an extraction batch holds,
  and the usage the scripted answer states. A control file, read at each request, makes the model fail, hold or stall
  a purpose, leave usage out, or state a cache split.
- `run.ts` (Bun): thirty scripted turns with a fold, then one turn in a second session, through Pi or OpenCode on a
  `direct_host_fixture` daemon with the pinned harness closures; it writes what the product says of the run.
- `tool-mode.ts`: the same thirty turns through `eidnara-host gateway --tools`, the script being the harness.
- `ab-gateway-probe.ts`: the comparison's own gateway class between a caller and the meter, five calls.
- `meter-to-calls.ts` with `crates/eval-core/examples/h191_scores.rs`: a metered run through the comparison's scores.

## The evidence (`runs/`)

- `meter-calls.jsonl`, `meter2-calls.jsonl`: the two meters' logs (two ran side by side on ports 18191 and 18291).
- `windows.tsv`: run, start, end (UTC). `summary.tsv`: run, door, purpose, calls, stated uncached input, cache read,
  cache written, stated output, request bytes, distinct request bodies, outcomes.
- One directory a run: `driver.log`, `turns.json`, `harness-totals*.json` (Pi's `get_session_stats`, OpenCode's
  messages), `status.json`, `session-status.json`, `capture-status.json`, `host.log`. `first-*` are the first four
  runs, before the second session and the store copies were added.
- `ab-xs1/`, `ab-c1/`: the repository's `eval:ab` (tiers xs and c, seed 7) with the second meter where Bedrock would stand.
- `requests-kept/`: the first request of each door and purpose, whole. `scores/`: the calls by task and what the
  scores print. `ab-gateway-probe.txt`: the probe's table.

The run names: `<harness>-<memory>-<n>` back to back with the script's own figures for the harness's turns;
`-paced` 2 s between turns; `-bytes` every call stated at a quarter of its bytes; `-warm` and `-cold` with a cache
split stated (a cache that lives 300 s, and one that lives 1 s); `-proto` on the prototype's build; `capture429`,
`fold429`, `nousage`, `capturelate`, `foldlate` with the scripted fault their name says; `tools-*` the tool mode.

## The prototypes on this branch

- `crates/eval-core`: `upkeep_tokens_cost`, the tokens of the product's own calls as a score.
- `packages/e2e-tests/scripts/eval-ab-report.ts`: a section for what the scripted turns sent.
- `crates/host-runtime`: the OpenCode model child starts in the working directory the Pi runs share.
