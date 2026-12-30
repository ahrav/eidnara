# The outside seat h304 (use, usability): the first run of the comparison, by the book

This directory is the kit and the record of one bet of an outside seat of the campaign eid-1. It is no part of the
product and no ticket lands it. The seat made a comparison of memory means as a newcomer, by `docs/evaluator.md` and
`packages/e2e-tests/README.md`, at `bd29b007b` (the head of `eid/eid-1/2258-eval-compare`, pull request #2366), on an
x86_64 worker, with the repository's scripted model in the provider's place. The findings went to the lead as requests
(`OUTSIDE-use-*`); `table-1.md` to `table-3.md` and `first-run-page.md` are copies of four of them.

| File | What it is |
| --- | --- |
| `workflow.json`, `labels.json`, `thresholds.json` | A workflow of the seat's own invention, `tide-gauge` (four tasks on a fresh and an aged project), with its labels and three bounds. |
| `inputs.json`, `inputs-both.json` | The fixed inputs for OpenCode 1.19.6 alone and for OpenCode and Pi 1.10.0, with the tools that each means offers the model, learned by eight failed starts. |
| `truth.json` | What the scripted model is told: each task's prompt, its query, its value and the values it replaced, and the sentences that the scripted extractor quotes. No run of a provider needs it. |
| `compare-with-scripted-model.ts` | 20 lines that call `main` of `packages/e2e-tests/scripts/eval-compare.ts` with `{ upstream: scriptedModel(truth) }`, since the command line takes no model but the provider's. |
| `stand-ins/` | `sudo`, `mount`, `umount`, `setpriv` that make no namespace, after `STAND_INS` of `packages/e2e-tests/src/ab-eval/invented-harness.ts`. The seat's worker runs under `no_new_privs`, so no sandbox stands there. A run with them is no run of record. |
| `step.sh`, `rec.sh`, `learn-pi-tools.sh`, `mistakes.sh` | The seat's own shell around each step: the command, its output, its status and its seconds into one log. |
| `steps/` | The log of every step that the tables name, as it was written. |
| `results/` | The report, the gate object, the scores, the manifest and the isolation records of the runs that the tables cite: `trial-5`, `record-7` (one harness), `record-8` (two), `c14-means-none`, and the isolation records at the default tip (`iso-main`). |
| `first-run-page.md` | The page that the documents owe a first-time operator, as the seat would add it to `packages/e2e-tests/README.md`. |

## To make the seat's trial again

In a clone at a commit that holds `eval:compare`, with `bun install --frozen-lockfile`, the release `direct_host_fixture`
and the addon built, OpenCode 1.19.6 and Node 24.24.0 on the PATH:

```
cd packages/e2e-tests
H304_CHECKOUT=<the clone> H304_TRUTH=<this directory>/truth.json bun <this directory>/compare-with-scripted-model.ts \
    --harnesses harnesses/opencode.json --workflow <this directory>/workflow.json --inputs <this directory>/inputs.json \
    --labels <this directory>/labels.json --thresholds <this directory>/thresholds.json --out <a new directory>
```

It took 286 s on the seat's worker (96 cores) and left 1.1 GB. No model call leaves the host.
