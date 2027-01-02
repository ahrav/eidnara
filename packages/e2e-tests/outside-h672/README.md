# The bench of the outside seat h672

Made-up runs of the comparison of memory means, lived by the tree's own driver (`src/ab-eval/compare.ts`) and scored by
the tree's own `eval_runner`. Every workflow, label, bound and answer here is invented by the seat; no model is asked and
no call leaves the loopback. It stands on the branch `eid-outside/eid-1/outside-h672-fields` alone and opens no pull
request. Each finding that it shows is a request of the seat, `OUTSIDE-explore-<name>`.

Each run keeps its records, its scores and its report under `H672_KEPT` (by default `~/research/outside/<run>/`) and
lives in `H672_ROOM` (by default a new directory under the temporary directory), which it leaves again. Run from
`packages/e2e-tests` with the pinned Node first on the PATH. Build first:
`cargo build -p daemon --example eval_runner --features eval-runner --locked`, and for the runs with a daemon
`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`,
`bun run eval:ab:build` and `bun run build:native` in `packages/shm-native`.

| program | what it lives | request |
| --- | --- | --- |
| `run-a-blank.ts` | four tasks, two of whose prompts list the value; `none,keyed` | `OUTSIDE-explore-blank` |
| `run-b-control.ts`, `run-b2-control-that-failed.ts` | a reader that works and one that abstains everywhere | `OUTSIDE-explore-control` |
| `run-cd-replicates-order.ts <name> <runs>` | twelve tasks again and again in both orders of `none,keyed` | `OUTSIDE-explore-replicates-and-order` |
| `run-e-opencode.ts <name> <runs> [both\|forward\|backward]` | OpenCode with the four means again and again; `H672_MEANS` names fewer | `OUTSIDE-explore-replicates-and-order`, `OUTSIDE-explore-index-upkeep`, `OUTSIDE-explore-time-as-lived`, `OUTSIDE-explore-store-size-read` |
| `analyze-e.ts <name>`, `spread.ts <labels> <thresholds> <run>...` | the tables of those runs, and a bound's word over several runs | the same |
| `run-h-unsettled.ts`, `run-i-unsettled-eidnara.ts` | a value where nothing was settled, with the keyed log and with Eidnara | `OUTSIDE-explore-unsettled`, `OUTSIDE-explore-unsettled-with-eidnara` |
| `run-j-task-order.ts` | two tasks of one session in both orders | `OUTSIDE-explore-task-order` |
| `check-generated-background.ts` | a count over worlds of the tree's generator; it starts nothing | `OUTSIDE-explore-blank-in-generated-worlds` |

`fixtures/` holds the records of two of the runs for the tests `crates/eval-core/tests/compare_blank_h672.rs` and
`compare_unsettled_h672.rs`.
