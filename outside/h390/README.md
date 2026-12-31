# Outside seat h390 (explore, system; for the source's statement O5.2)

4 hours from 01:47 UTC on 31 December 2026, host x86_64, the default branch read at `74b2e19ffc`.

The bet: retrieval as the built system holds it twice. The Find of the tool mode (`memory_find`, all that a harness
with tool access alone is given) beside the `eidnara_search` of a plugin harness in which automatic capture, context
selection, summarization and history edits are all switched off, on one store and the repository's own 60 memories
and 24 paraphrased questions; and a prototype in which the gateway's Find follows the daemon's search route.

## What stands where

- `crates/portable-gateway/src/find.rs`, `route.rs`: the prototype, three commits on this branch (`ef666aed09`,
  `810c33f25b`, `9bfe67ca46`). A gateway whose launch sets `EIDNARA_H390_FIND_ORDER` to `matching`, `append`, `any`
  or `behind` asks `retrieval.query` on the binding's route and orders a Find's results by it. Unset, the Find is the
  default branch's. `behind` is the order the seat's third finding proposes: the default branch's order for the rows
  that hold a term of the query, and behind them the rows that the route ranks and that hold none.
- `rig/retrieval-roads.test.ts`: the three roads (plugin search in OpenCode and Pi, the gateway's Find, the tool
  mode's `memory_find`) in two states of one daemon of the built payload (a standard installation; search admission
  installed and the projection caught up), with the prototype's orders and the time of a Find under each.
- `rig/route-order-must-nots.test.ts`: eight things an order by the route must not do, each under every order.
- `rig/comparison-world.test.ts`: the standing comparison's own statements and probes through the roads and the orders.
- `rig/keyword-queries.test.ts`, `rig/keyword-queries.ts`: the roads and the orders asked by words, four sets of 60
  queries made by rule from the memories.
- `rig/trace-version-2.test.ts`: the route's answer to a version 1 and a version 2 binding. Its first run had a trace
  on standard error in the working tree, which is in no commit; on the branch's head it prints the results alone.
- `rig/roads.ts`: what the test files share. `rig/paraphrase-set.ts`: the two lists, copied by sed from
  `packages/e2e-tests/tests/fixture-production-search.test.ts`. `rig/shared-terms.ts`: the count by hand of the terms
  each question shares with its memory.
- `rig/counts.jq`, `rig/table.jq`, `rig/must-nots.jq`, `rig/keyword-counts.jq`, `rig/world-counts.jq`: the tables of the requests from the
  reports.
- `rig/*.sh`: the commands as they ran on the seat's host, with its paths.
- `records/`: each run's report and log. `roads-tip-1`, `roads-tip-2`: the default branch's build. `roads-proto-1`,
  `roads-must-nots-1`: the first prototype commit. `roads-proto-2`, `roads-must-nots-2`, `-3`, `roads-keywords-1`: the
  second. `roads-proto-3`, `roads-must-nots-4`, `roads-keywords-2`, `-3`: the third. `roads-release-1`: the third as a
  release build in a production payload, for the times. `roads-world-1`, `-2`: the comparison's world, the third commit.
  `baseline-fixture-production-search.log`: the repository's own test of the plugin's two search routes, unchanged.
- `requests/`: the seat's requests as filed, with the lead's answers that had come.

## To run it again

Build as `rig/build1.sh`, `rig/build2.sh` and `rig/build3.sh` do (the daemon's binary and examples, the locked inputs,
the addon, the development payload, the two plugins), then from `packages/e2e-tests`:

```
EIDNARA_E2E_PAYLOAD_DIR=<checkout>/packages/host-linux-x64-gnu \
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<checkout>/target/debug/examples/direct_host_fixture \
EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN=<checkout>/target/debug/examples/search_admission_records \
H390_OUT=<report.json> bun test ../../outside/h390/rig/retrieval-roads.test.ts --timeout 1500000
```

A run takes about three minutes. The files are no part of the repository's suite: `packages/e2e-tests/mode-manifest.json`
lists none of them, and they stand outside `packages/`.
