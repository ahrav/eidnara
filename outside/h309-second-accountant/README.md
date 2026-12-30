# The second accountant (seat outside-h309-system)

An outside seat's prototype, on a branch of its own. It opens no pull request and changes no file of the product.

The comparison of memory means (`docs/evaluator.md`, "Comparison of memory means") prints a report from the records of
a run. This directory holds a second computation of every figure of that report, written from the document alone, and
the runs that lay the two side by side.

| File | What it is |
| --- | --- |
| `accountant.ts` | The second accountant: the scores and the report's table from `records/` and a labels file. It imports nothing of the repository. It stood on the remote (commit `56e23451b`) before the seat opened the scorer's source, and has not changed since. |
| `fuzz.ts`, `fuzz-loop.sh` | A generator of runs inside the document's form, and the loop that scores each with `eval_runner compare-score`, writes its report with `compare-report` and lays the accountant beside both. |
| `run-compare.ts`, `world.ts` | One whole scripted run through the repository's driver with an invented workflow, labels and bounds of the seat's own, and a ledger of every request and answer at the model's boundary. |
| `from-ledger.ts` | The run's records made a second time from that ledger and the keyed arms' logs. |
| `from-opencode-db.ts` | The same from the files that a run keeps by itself: OpenCode's own session store and the keyed log. |
| `mutants.ts`, `mutation-run.sh` | Twenty planted defects for the scorer and the report, and the loop that asks the crate's own tests and the second accountant about each. |
| `two-rules.ts` | The whole-word rule of the document beside the one of `packages/e2e-tests/src/ab-eval/world.ts`. |
| `run-r1/` | The run of 02:58 UTC on 30 December 2026 at `4b1fc29ab`: records, scores, report, ledger, logs, OpenCode's stores, tables. |

## Again

```sh
# the two accountants on the run that is kept here
bun accountant.ts --records run-r1/records --labels run-r1/labels.json --thresholds run-r1/thresholds.json \
    --scores run-r1/scores.json --report run-r1/report/report.md

# on the repository's invented fixture
F=../../crates/eval-core/testdata/compare
bun accountant.ts --records $F/run-invented-report/records --labels $F/labels.json --thresholds $F/thresholds.json \
    --scores $F/run-invented-report/scores.json --report $F/run-invented-report/report.md

# on generated runs (needs target/debug/examples/eval_runner:
#   cargo build -p daemon --example eval_runner --features eval-runner --locked)
./fuzz-loop.sh "$(mktemp -d)" 1 200

# the records again from the raw records, and from the run's own files
xz -dk run-r1/ledger.jsonl.xz
bun from-ledger.ts --ledger run-r1/ledger.jsonl --run run-r1 --workflow run-r1/workflow.json --labels run-r1/labels.json --out /tmp/raw
for arm in run-r1/ocdb/*; do xz -dk "$arm/opencode.db.xz"; done
bun from-opencode-db.ts --dbs run-r1/ocdb --run run-r1 --workflow run-r1/workflow.json --out /tmp/own.tsv --records-out /tmp/own/records

# a whole run (OpenCode 1.19.6 and the Node of line 24 on PATH, the fixture and the shared-memory addon built)
PATH=/opt/node/line-24/bin:$PATH bun run-compare.ts "$(mktemp -d)/r"
```

The results stand in the seat's requests (`OUTSIDE-explore-table-1.md`, `OUTSIDE-explore-table-2.md` and the findings
they name), copied under `requests/`.
