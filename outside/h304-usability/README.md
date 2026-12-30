# The outside seat h304 (use, usability): the first run of the comparison, by the book

This directory is the kit and the record of one bet of an outside seat of the campaign eid-1. It is no part of the
product and no ticket lands it. The seat made a comparison of memory means as a newcomer, by `docs/evaluator.md` and
`packages/e2e-tests/README.md`, at the head of `eid/eid-1/2258-eval-compare` (pull request #2366: `bd29b007b`, and
again at `323874e21`), on an x86_64 worker, with the repository's scripted model in the provider's place. The findings
went to the lead as requests; `requests/` holds a copy of each as it stood when this was pushed.

| File | What it is |
| --- | --- |
| `requests/` | The bet, the table of step by outcome in four parts, the page for a first-time operator, eight findings and the result. |
| `table-1.md` to `table-4.md`, `first-run-page.md` | The table and the page again, as files of their own. |
| `patches/` | Three patches against `323874e21` (the head of pull request #2366), each of which applies alone with `git apply`, and 0003 behind 0001 with `git apply -3`, and a fourth, 0004, against the default tip `4b1fc29ab`, which is 0001 for the landed `eval:ab` (66 pass, 4 skip, 0 fail of `bun test scripts/eval-ab.test.ts src/ab-eval/procs.test.ts` with it and without it): 0001 ends an arm's processes where a signal ends the command (prototype of the finding `stopped-command-leaves-processes`); 0002 adds the page to `packages/e2e-tests/README.md`; 0003 gives the command a flag `--scripted` for a trial with the scripted model (prototype of the finding `no-model-but-the-providers`). With 0001 and 0003 applied `bunx biome check`, `bunx tsc --noEmit -p tsconfig.json` and `bun test scripts/eval-compare.test.ts` (33 pass) are clean. None carries a test of its own. |
| `workflow.json`, `labels.json`, `thresholds.json` | A workflow of the seat's own invention, `tide-gauge` (four tasks on a fresh and an aged project), with its labels and three bounds. |
| `inputs.json`, `inputs-both.json` | The fixed inputs for OpenCode 1.19.6 alone and for OpenCode and Pi 1.10.0, with the tools that each means offers the model, learned by eight failed starts. `inputs-guess.json` is the first guess. |
| `truth.json` | What the scripted model is told: each task's prompt, its query, its value and the values it replaced, and the sentences that the scripted extractor quotes. |
| `labels-wrong-workflow.json`, `thresholds-not-lowest.json`, `truth-no-captures.json`, `inputs-short-deadline.json` | The four files of a first-time operator's slips (table part 3, rows 50 to 53). |
| `compare-with-scripted-model.ts`, `ab-with-scripted-model.ts` | The seat's wrappers; the second is the same for `eval:ab` of the default branch. The first: `main` of `packages/e2e-tests/scripts/eval-compare.ts` with `{ upstream: scriptedModel(truth) }`, since the command line takes no model but the provider's. |
| `stand-ins/` | `sudo`, `mount`, `umount`, `setpriv` that make no namespace, after `STAND_INS` of `packages/e2e-tests/src/ab-eval/invented-harness.ts`. The seat's worker runs under `no_new_privs`, so no sandbox stands there. A run with them is no run of record. |
| `step.sh`, `rec.sh`, `learn-pi-tools.sh`, `mistakes.sh`, `recheck.sh`, `signal-test.sh`, `ab-signal-test.sh` | The seat's own shell around each step: the command, its output, its status and its seconds into one log. |
| `steps/` | The log of every step that the tables name, as it was written. |
| `results/` | The report, the gate object, the scores, the manifest and the isolation records of the runs that the tables cite: `trial-5`, `pi-5`, `record-7` (one harness), `record-8` (two), `c14-means-none`, `r12` (the whole run at `323874e21`), the isolation records at the default tip (`iso-main`), and `hand-assembled`, the report and the object of a directory put together by hand (table part 4, row 78), which is of no run. |

## To make the seat's trial again

In a clone at a commit that holds `eval:compare`, with `bun install --frozen-lockfile`, the release `direct_host_fixture`
and the addon built, OpenCode 1.19.6 and Node 24.24.0 on the PATH:

```
cd packages/e2e-tests
H304_CHECKOUT=<the clone> H304_TRUTH=<this directory>/truth.json bun <this directory>/compare-with-scripted-model.ts \
    --harnesses harnesses/opencode.json --workflow <this directory>/workflow.json --inputs <this directory>/inputs.json \
    --labels <this directory>/labels.json --thresholds <this directory>/thresholds.json --out <a new directory>
```

It took 286 s on the seat's worker (96 cores) the first time and left 1.1 GB. No model call leaves the host.
